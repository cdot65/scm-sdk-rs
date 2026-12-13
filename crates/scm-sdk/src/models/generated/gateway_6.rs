//! Generated native models. Regenerate with tools/generate_models.py.
#![allow(clippy::large_enum_variant)]
#![allow(unused_imports)]
use super::support::*;
use super::*;
use crate::data::{FiniteNumber, JsonObject, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayKnownRateLimitType {
    Requests,
    Tokens,
    Unknown(String),
}
impl GatewayKnownRateLimitType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Requests => "requests",
            Self::Tokens => "tokens",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayKnownRateLimitType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayKnownRateLimitType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "requests" => Self::Requests,
            "tokens" => Self::Tokens,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayKnownRateLimitType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayKnownRateLimitType([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayKnownRateLimitUnit {
    Rpd,
    Rph,
    Rpm,
    Rps,
    Rpw,
    Unknown(String),
}
impl GatewayKnownRateLimitUnit {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Rpd => "rpd",
            Self::Rph => "rph",
            Self::Rpm => "rpm",
            Self::Rps => "rps",
            Self::Rpw => "rpw",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayKnownRateLimitUnit {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayKnownRateLimitUnit {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "rpd" => Self::Rpd,
            "rph" => Self::Rph,
            "rpm" => Self::Rpm,
            "rps" => Self::Rps,
            "rpw" => Self::Rpw,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayKnownRateLimitUnit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayKnownRateLimitUnit([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001401`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayLogExportsClientCreateRequest {
    #[serde(rename = "workspace_id", default)]
    pub workspace_id: Optional<String>,
    #[serde(rename = "filters")]
    pub filters: GatewayLogExportsClientCreateRequestFilters,
    #[serde(rename = "requested_data")]
    pub requested_data: GatewayRequestLogExportsRequestedData,
    #[serde(rename = "description")]
    pub description: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayLogExportsClientCreateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["workspace_id", "filters", "requested_data", "description"];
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
        if !self.workspace_id.is_unset() {
            map.serialize_entry("workspace_id", &self.workspace_id)?;
        }
        map.serialize_entry("filters", &self.filters)?;
        map.serialize_entry("requested_data", &self.requested_data)?;
        map.serialize_entry("description", &self.description)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayLogExportsClientCreateRequest {
    pub fn builder() -> GatewayLogExportsClientCreateRequestBuilder {
        GatewayLogExportsClientCreateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001401";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayLogExportsClientCreateRequestBuilder {
    workspace_id: Optional<String>,
    filters: Option<GatewayLogExportsClientCreateRequestFilters>,
    requested_data: Option<GatewayRequestLogExportsRequestedData>,
    description: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayLogExportsClientCreateRequestBuilder {
    pub fn workspace_id(mut self, value: Optional<String>) -> Self {
        self.workspace_id = value;
        self
    }
    pub fn filters(mut self, value: GatewayLogExportsClientCreateRequestFilters) -> Self {
        self.filters = Some(value);
        self
    }
    pub fn requested_data(mut self, value: GatewayRequestLogExportsRequestedData) -> Self {
        self.requested_data = Some(value);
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
    pub fn build(self) -> crate::Result<GatewayLogExportsClientCreateRequest> {
        Ok(GatewayLogExportsClientCreateRequest {
            workspace_id: self.workspace_id,
            filters: self
                .filters
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            requested_data: self
                .requested_data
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
    ) -> crate::Result<GatewayLogExportsClientCreateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayLogExportsClientCreateRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayLogExportsClientCreateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayLogExportsClientCreateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayLogExportsClientCreateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayLogExportsClientCreateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001405`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayLogExportsClientCreateRequestFilters {
    #[serde(rename = "time_of_generation_min")]
    pub time_of_generation_min: String,
    #[serde(rename = "time_of_generation_max")]
    pub time_of_generation_max: String,
    #[serde(rename = "total_units_min", default)]
    pub total_units_min: Optional<FiniteNumber>,
    #[serde(rename = "total_units_max", default)]
    pub total_units_max: Optional<FiniteNumber>,
    #[serde(rename = "cost_min", default)]
    pub cost_min: Optional<FiniteNumber>,
    #[serde(rename = "cost_max", default)]
    pub cost_max: Optional<FiniteNumber>,
    #[serde(rename = "ai_model", default)]
    pub ai_model: Optional<String>,
    #[serde(rename = "prompt_token_min", default)]
    pub prompt_token_min: Optional<FiniteNumber>,
    #[serde(rename = "prompt_token_max", default)]
    pub prompt_token_max: Optional<FiniteNumber>,
    #[serde(rename = "completion_token_min", default)]
    pub completion_token_min: Optional<FiniteNumber>,
    #[serde(rename = "completion_token_max", default)]
    pub completion_token_max: Optional<FiniteNumber>,
    #[serde(rename = "status_code", default)]
    pub status_code: Optional<String>,
    #[serde(rename = "metadata", default)]
    pub metadata: Optional<GatewayLogExportsClientCreateRequestFiltersMetadata>,
    #[serde(rename = "ai_org_model", default)]
    pub ai_org_model: Optional<String>,
    #[serde(rename = "weighted_feedback_min", default)]
    pub weighted_feedback_min: Optional<FiniteNumber>,
    #[serde(rename = "weighted_feedback_max", default)]
    pub weighted_feedback_max: Optional<FiniteNumber>,
    #[serde(rename = "virtual_keys", default)]
    pub virtual_keys: Optional<String>,
    #[serde(rename = "trace_id", default)]
    pub trace_id: Optional<String>,
    #[serde(rename = "configs", default)]
    pub configs: Optional<String>,
    #[serde(rename = "workspace_slug", default)]
    pub workspace_slug: Optional<String>,
    #[serde(rename = "prompt_slug", default)]
    pub prompt_slug: Optional<String>,
    #[serde(rename = "page_size", default)]
    pub page_size: Optional<FiniteNumber>,
    #[serde(rename = "current_page", default)]
    pub current_page: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayLogExportsClientCreateRequestFilters {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "time_of_generation_min",
            "time_of_generation_max",
            "total_units_min",
            "total_units_max",
            "cost_min",
            "cost_max",
            "ai_model",
            "prompt_token_min",
            "prompt_token_max",
            "completion_token_min",
            "completion_token_max",
            "status_code",
            "metadata",
            "ai_org_model",
            "weighted_feedback_min",
            "weighted_feedback_max",
            "virtual_keys",
            "trace_id",
            "configs",
            "workspace_slug",
            "prompt_slug",
            "page_size",
            "current_page",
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
        map.serialize_entry("time_of_generation_min", &self.time_of_generation_min)?;
        map.serialize_entry("time_of_generation_max", &self.time_of_generation_max)?;
        if !self.total_units_min.is_unset() {
            map.serialize_entry("total_units_min", &self.total_units_min)?;
        }
        if !self.total_units_max.is_unset() {
            map.serialize_entry("total_units_max", &self.total_units_max)?;
        }
        if !self.cost_min.is_unset() {
            map.serialize_entry("cost_min", &self.cost_min)?;
        }
        if !self.cost_max.is_unset() {
            map.serialize_entry("cost_max", &self.cost_max)?;
        }
        if !self.ai_model.is_unset() {
            map.serialize_entry("ai_model", &self.ai_model)?;
        }
        if !self.prompt_token_min.is_unset() {
            map.serialize_entry("prompt_token_min", &self.prompt_token_min)?;
        }
        if !self.prompt_token_max.is_unset() {
            map.serialize_entry("prompt_token_max", &self.prompt_token_max)?;
        }
        if !self.completion_token_min.is_unset() {
            map.serialize_entry("completion_token_min", &self.completion_token_min)?;
        }
        if !self.completion_token_max.is_unset() {
            map.serialize_entry("completion_token_max", &self.completion_token_max)?;
        }
        if !self.status_code.is_unset() {
            map.serialize_entry("status_code", &self.status_code)?;
        }
        if !self.metadata.is_unset() {
            map.serialize_entry("metadata", &self.metadata)?;
        }
        if !self.ai_org_model.is_unset() {
            map.serialize_entry("ai_org_model", &self.ai_org_model)?;
        }
        if !self.weighted_feedback_min.is_unset() {
            map.serialize_entry("weighted_feedback_min", &self.weighted_feedback_min)?;
        }
        if !self.weighted_feedback_max.is_unset() {
            map.serialize_entry("weighted_feedback_max", &self.weighted_feedback_max)?;
        }
        if !self.virtual_keys.is_unset() {
            map.serialize_entry("virtual_keys", &self.virtual_keys)?;
        }
        if !self.trace_id.is_unset() {
            map.serialize_entry("trace_id", &self.trace_id)?;
        }
        if !self.configs.is_unset() {
            map.serialize_entry("configs", &self.configs)?;
        }
        if !self.workspace_slug.is_unset() {
            map.serialize_entry("workspace_slug", &self.workspace_slug)?;
        }
        if !self.prompt_slug.is_unset() {
            map.serialize_entry("prompt_slug", &self.prompt_slug)?;
        }
        if !self.page_size.is_unset() {
            map.serialize_entry("page_size", &self.page_size)?;
        }
        if !self.current_page.is_unset() {
            map.serialize_entry("current_page", &self.current_page)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayLogExportsClientCreateRequestFilters {
    pub fn builder() -> GatewayLogExportsClientCreateRequestFiltersBuilder {
        GatewayLogExportsClientCreateRequestFiltersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001405";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayLogExportsClientCreateRequestFiltersBuilder {
    time_of_generation_min: Option<String>,
    time_of_generation_max: Option<String>,
    total_units_min: Optional<FiniteNumber>,
    total_units_max: Optional<FiniteNumber>,
    cost_min: Optional<FiniteNumber>,
    cost_max: Optional<FiniteNumber>,
    ai_model: Optional<String>,
    prompt_token_min: Optional<FiniteNumber>,
    prompt_token_max: Optional<FiniteNumber>,
    completion_token_min: Optional<FiniteNumber>,
    completion_token_max: Optional<FiniteNumber>,
    status_code: Optional<String>,
    metadata: Optional<GatewayLogExportsClientCreateRequestFiltersMetadata>,
    ai_org_model: Optional<String>,
    weighted_feedback_min: Optional<FiniteNumber>,
    weighted_feedback_max: Optional<FiniteNumber>,
    virtual_keys: Optional<String>,
    trace_id: Optional<String>,
    configs: Optional<String>,
    workspace_slug: Optional<String>,
    prompt_slug: Optional<String>,
    page_size: Optional<FiniteNumber>,
    current_page: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayLogExportsClientCreateRequestFiltersBuilder {
    pub fn time_of_generation_min(mut self, value: String) -> Self {
        self.time_of_generation_min = Some(value);
        self
    }
    pub fn time_of_generation_max(mut self, value: String) -> Self {
        self.time_of_generation_max = Some(value);
        self
    }
    pub fn total_units_min(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total_units_min = value;
        self
    }
    pub fn total_units_max(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total_units_max = value;
        self
    }
    pub fn cost_min(mut self, value: Optional<FiniteNumber>) -> Self {
        self.cost_min = value;
        self
    }
    pub fn cost_max(mut self, value: Optional<FiniteNumber>) -> Self {
        self.cost_max = value;
        self
    }
    pub fn ai_model(mut self, value: Optional<String>) -> Self {
        self.ai_model = value;
        self
    }
    pub fn prompt_token_min(mut self, value: Optional<FiniteNumber>) -> Self {
        self.prompt_token_min = value;
        self
    }
    pub fn prompt_token_max(mut self, value: Optional<FiniteNumber>) -> Self {
        self.prompt_token_max = value;
        self
    }
    pub fn completion_token_min(mut self, value: Optional<FiniteNumber>) -> Self {
        self.completion_token_min = value;
        self
    }
    pub fn completion_token_max(mut self, value: Optional<FiniteNumber>) -> Self {
        self.completion_token_max = value;
        self
    }
    pub fn status_code(mut self, value: Optional<String>) -> Self {
        self.status_code = value;
        self
    }
    pub fn metadata(
        mut self,
        value: Optional<GatewayLogExportsClientCreateRequestFiltersMetadata>,
    ) -> Self {
        self.metadata = value;
        self
    }
    pub fn ai_org_model(mut self, value: Optional<String>) -> Self {
        self.ai_org_model = value;
        self
    }
    pub fn weighted_feedback_min(mut self, value: Optional<FiniteNumber>) -> Self {
        self.weighted_feedback_min = value;
        self
    }
    pub fn weighted_feedback_max(mut self, value: Optional<FiniteNumber>) -> Self {
        self.weighted_feedback_max = value;
        self
    }
    pub fn virtual_keys(mut self, value: Optional<String>) -> Self {
        self.virtual_keys = value;
        self
    }
    pub fn trace_id(mut self, value: Optional<String>) -> Self {
        self.trace_id = value;
        self
    }
    pub fn configs(mut self, value: Optional<String>) -> Self {
        self.configs = value;
        self
    }
    pub fn workspace_slug(mut self, value: Optional<String>) -> Self {
        self.workspace_slug = value;
        self
    }
    pub fn prompt_slug(mut self, value: Optional<String>) -> Self {
        self.prompt_slug = value;
        self
    }
    pub fn page_size(mut self, value: Optional<FiniteNumber>) -> Self {
        self.page_size = value;
        self
    }
    pub fn current_page(mut self, value: Optional<FiniteNumber>) -> Self {
        self.current_page = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayLogExportsClientCreateRequestFilters> {
        Ok(GatewayLogExportsClientCreateRequestFilters {
            time_of_generation_min: self
                .time_of_generation_min
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            time_of_generation_max: self
                .time_of_generation_max
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total_units_min: self.total_units_min,
            total_units_max: self.total_units_max,
            cost_min: self.cost_min,
            cost_max: self.cost_max,
            ai_model: self.ai_model,
            prompt_token_min: self.prompt_token_min,
            prompt_token_max: self.prompt_token_max,
            completion_token_min: self.completion_token_min,
            completion_token_max: self.completion_token_max,
            status_code: self.status_code,
            metadata: self.metadata,
            ai_org_model: self.ai_org_model,
            weighted_feedback_min: self.weighted_feedback_min,
            weighted_feedback_max: self.weighted_feedback_max,
            virtual_keys: self.virtual_keys,
            trace_id: self.trace_id,
            configs: self.configs,
            workspace_slug: self.workspace_slug,
            prompt_slug: self.prompt_slug,
            page_size: self.page_size,
            current_page: self.current_page,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayLogExportsClientCreateRequestFilters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayLogExportsClientCreateRequestFilters::parse(value, mode)
    }
}
impl fmt::Debug for GatewayLogExportsClientCreateRequestFiltersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayLogExportsClientCreateRequestFiltersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayLogExportsClientCreateRequestFilters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayLogExportsClientCreateRequestFilters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001430`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayLogExportsClientCreateRequestFiltersMetadata {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayLogExportsClientCreateRequestFiltersMetadata {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayLogExportsClientCreateRequestFiltersMetadata {
    pub fn builder() -> GatewayLogExportsClientCreateRequestFiltersMetadataBuilder {
        GatewayLogExportsClientCreateRequestFiltersMetadataBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001430";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayLogExportsClientCreateRequestFiltersMetadataBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayLogExportsClientCreateRequestFiltersMetadataBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayLogExportsClientCreateRequestFiltersMetadata> {
        Ok(GatewayLogExportsClientCreateRequestFiltersMetadata {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayLogExportsClientCreateRequestFiltersMetadata> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayLogExportsClientCreateRequestFiltersMetadata::parse(value, mode)
    }
}
impl fmt::Debug for GatewayLogExportsClientCreateRequestFiltersMetadataBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayLogExportsClientCreateRequestFiltersMetadataBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayLogExportsClientCreateRequestFiltersMetadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayLogExportsClientCreateRequestFiltersMetadata([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001452`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayLogExportsClientCreateResponse {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "total", default)]
    pub total: Optional<FiniteNumber>,
    #[serde(rename = "object")]
    pub object: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayLogExportsClientCreateResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "total", "object"];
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
        if !self.total.is_unset() {
            map.serialize_entry("total", &self.total)?;
        }
        map.serialize_entry("object", &self.object)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayLogExportsClientCreateResponse {
    pub fn builder() -> GatewayLogExportsClientCreateResponseBuilder {
        GatewayLogExportsClientCreateResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001452";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayLogExportsClientCreateResponseBuilder {
    id: Option<String>,
    total: Optional<FiniteNumber>,
    object: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayLogExportsClientCreateResponseBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn total(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total = value;
        self
    }
    pub fn object(mut self, value: String) -> Self {
        self.object = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayLogExportsClientCreateResponse> {
        Ok(GatewayLogExportsClientCreateResponse {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total: self.total,
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayLogExportsClientCreateResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayLogExportsClientCreateResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayLogExportsClientCreateResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayLogExportsClientCreateResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayLogExportsClientCreateResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayLogExportsClientCreateResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001322`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayLogExportsClientListOptions {
    #[serde(rename = "workspace_id", default)]
    pub workspace_id: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayLogExportsClientListOptions {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["workspace_id"];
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
        if !self.workspace_id.is_unset() {
            map.serialize_entry("workspace_id", &self.workspace_id)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayLogExportsClientListOptions {
    pub fn builder() -> GatewayLogExportsClientListOptionsBuilder {
        GatewayLogExportsClientListOptionsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001322";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayLogExportsClientListOptionsBuilder {
    workspace_id: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayLogExportsClientListOptionsBuilder {
    pub fn workspace_id(mut self, value: Optional<String>) -> Self {
        self.workspace_id = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayLogExportsClientListOptions> {
        Ok(GatewayLogExportsClientListOptions {
            workspace_id: self.workspace_id,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayLogExportsClientListOptions> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayLogExportsClientListOptions::parse(value, mode)
    }
}
impl fmt::Debug for GatewayLogExportsClientListOptionsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayLogExportsClientListOptionsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayLogExportsClientListOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayLogExportsClientListOptions([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001458`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayLogExportsClientUpdateRequest {
    #[serde(rename = "workspace_id", default)]
    pub workspace_id: Optional<String>,
    #[serde(rename = "filters")]
    pub filters: GatewayLogExportsClientUpdateRequestFilters,
    #[serde(rename = "requested_data", default)]
    pub requested_data: Optional<GatewayRequestLogExportsRequestedData>,
    #[serde(rename = "description")]
    pub description: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayLogExportsClientUpdateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["workspace_id", "filters", "requested_data", "description"];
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
        if !self.workspace_id.is_unset() {
            map.serialize_entry("workspace_id", &self.workspace_id)?;
        }
        map.serialize_entry("filters", &self.filters)?;
        if !self.requested_data.is_unset() {
            map.serialize_entry("requested_data", &self.requested_data)?;
        }
        map.serialize_entry("description", &self.description)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayLogExportsClientUpdateRequest {
    pub fn builder() -> GatewayLogExportsClientUpdateRequestBuilder {
        GatewayLogExportsClientUpdateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001458";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayLogExportsClientUpdateRequestBuilder {
    workspace_id: Optional<String>,
    filters: Option<GatewayLogExportsClientUpdateRequestFilters>,
    requested_data: Optional<GatewayRequestLogExportsRequestedData>,
    description: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayLogExportsClientUpdateRequestBuilder {
    pub fn workspace_id(mut self, value: Optional<String>) -> Self {
        self.workspace_id = value;
        self
    }
    pub fn filters(mut self, value: GatewayLogExportsClientUpdateRequestFilters) -> Self {
        self.filters = Some(value);
        self
    }
    pub fn requested_data(
        mut self,
        value: Optional<GatewayRequestLogExportsRequestedData>,
    ) -> Self {
        self.requested_data = value;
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
    pub fn build(self) -> crate::Result<GatewayLogExportsClientUpdateRequest> {
        Ok(GatewayLogExportsClientUpdateRequest {
            workspace_id: self.workspace_id,
            filters: self
                .filters
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            requested_data: self.requested_data,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayLogExportsClientUpdateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayLogExportsClientUpdateRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayLogExportsClientUpdateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayLogExportsClientUpdateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayLogExportsClientUpdateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayLogExportsClientUpdateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001462`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayLogExportsClientUpdateRequestFilters {
    #[serde(rename = "time_of_generation_min")]
    pub time_of_generation_min: String,
    #[serde(rename = "time_of_generation_max")]
    pub time_of_generation_max: String,
    #[serde(rename = "total_units_min", default)]
    pub total_units_min: Optional<FiniteNumber>,
    #[serde(rename = "total_units_max", default)]
    pub total_units_max: Optional<FiniteNumber>,
    #[serde(rename = "cost_min", default)]
    pub cost_min: Optional<FiniteNumber>,
    #[serde(rename = "cost_max", default)]
    pub cost_max: Optional<FiniteNumber>,
    #[serde(rename = "ai_model", default)]
    pub ai_model: Optional<String>,
    #[serde(rename = "prompt_token_min", default)]
    pub prompt_token_min: Optional<FiniteNumber>,
    #[serde(rename = "prompt_token_max", default)]
    pub prompt_token_max: Optional<FiniteNumber>,
    #[serde(rename = "completion_token_min", default)]
    pub completion_token_min: Optional<FiniteNumber>,
    #[serde(rename = "completion_token_max", default)]
    pub completion_token_max: Optional<FiniteNumber>,
    #[serde(rename = "status_code", default)]
    pub status_code: Optional<String>,
    #[serde(rename = "metadata", default)]
    pub metadata: Optional<GatewayLogExportsClientUpdateRequestFiltersMetadata>,
    #[serde(rename = "ai_org_model", default)]
    pub ai_org_model: Optional<String>,
    #[serde(rename = "weighted_feedback_min", default)]
    pub weighted_feedback_min: Optional<FiniteNumber>,
    #[serde(rename = "weighted_feedback_max", default)]
    pub weighted_feedback_max: Optional<FiniteNumber>,
    #[serde(rename = "virtual_keys", default)]
    pub virtual_keys: Optional<String>,
    #[serde(rename = "trace_id", default)]
    pub trace_id: Optional<String>,
    #[serde(rename = "configs", default)]
    pub configs: Optional<String>,
    #[serde(rename = "workspace_slug", default)]
    pub workspace_slug: Optional<String>,
    #[serde(rename = "prompt_slug", default)]
    pub prompt_slug: Optional<String>,
    #[serde(rename = "page_size", default)]
    pub page_size: Optional<FiniteNumber>,
    #[serde(rename = "current_page", default)]
    pub current_page: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayLogExportsClientUpdateRequestFilters {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "time_of_generation_min",
            "time_of_generation_max",
            "total_units_min",
            "total_units_max",
            "cost_min",
            "cost_max",
            "ai_model",
            "prompt_token_min",
            "prompt_token_max",
            "completion_token_min",
            "completion_token_max",
            "status_code",
            "metadata",
            "ai_org_model",
            "weighted_feedback_min",
            "weighted_feedback_max",
            "virtual_keys",
            "trace_id",
            "configs",
            "workspace_slug",
            "prompt_slug",
            "page_size",
            "current_page",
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
        map.serialize_entry("time_of_generation_min", &self.time_of_generation_min)?;
        map.serialize_entry("time_of_generation_max", &self.time_of_generation_max)?;
        if !self.total_units_min.is_unset() {
            map.serialize_entry("total_units_min", &self.total_units_min)?;
        }
        if !self.total_units_max.is_unset() {
            map.serialize_entry("total_units_max", &self.total_units_max)?;
        }
        if !self.cost_min.is_unset() {
            map.serialize_entry("cost_min", &self.cost_min)?;
        }
        if !self.cost_max.is_unset() {
            map.serialize_entry("cost_max", &self.cost_max)?;
        }
        if !self.ai_model.is_unset() {
            map.serialize_entry("ai_model", &self.ai_model)?;
        }
        if !self.prompt_token_min.is_unset() {
            map.serialize_entry("prompt_token_min", &self.prompt_token_min)?;
        }
        if !self.prompt_token_max.is_unset() {
            map.serialize_entry("prompt_token_max", &self.prompt_token_max)?;
        }
        if !self.completion_token_min.is_unset() {
            map.serialize_entry("completion_token_min", &self.completion_token_min)?;
        }
        if !self.completion_token_max.is_unset() {
            map.serialize_entry("completion_token_max", &self.completion_token_max)?;
        }
        if !self.status_code.is_unset() {
            map.serialize_entry("status_code", &self.status_code)?;
        }
        if !self.metadata.is_unset() {
            map.serialize_entry("metadata", &self.metadata)?;
        }
        if !self.ai_org_model.is_unset() {
            map.serialize_entry("ai_org_model", &self.ai_org_model)?;
        }
        if !self.weighted_feedback_min.is_unset() {
            map.serialize_entry("weighted_feedback_min", &self.weighted_feedback_min)?;
        }
        if !self.weighted_feedback_max.is_unset() {
            map.serialize_entry("weighted_feedback_max", &self.weighted_feedback_max)?;
        }
        if !self.virtual_keys.is_unset() {
            map.serialize_entry("virtual_keys", &self.virtual_keys)?;
        }
        if !self.trace_id.is_unset() {
            map.serialize_entry("trace_id", &self.trace_id)?;
        }
        if !self.configs.is_unset() {
            map.serialize_entry("configs", &self.configs)?;
        }
        if !self.workspace_slug.is_unset() {
            map.serialize_entry("workspace_slug", &self.workspace_slug)?;
        }
        if !self.prompt_slug.is_unset() {
            map.serialize_entry("prompt_slug", &self.prompt_slug)?;
        }
        if !self.page_size.is_unset() {
            map.serialize_entry("page_size", &self.page_size)?;
        }
        if !self.current_page.is_unset() {
            map.serialize_entry("current_page", &self.current_page)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayLogExportsClientUpdateRequestFilters {
    pub fn builder() -> GatewayLogExportsClientUpdateRequestFiltersBuilder {
        GatewayLogExportsClientUpdateRequestFiltersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001462";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayLogExportsClientUpdateRequestFiltersBuilder {
    time_of_generation_min: Option<String>,
    time_of_generation_max: Option<String>,
    total_units_min: Optional<FiniteNumber>,
    total_units_max: Optional<FiniteNumber>,
    cost_min: Optional<FiniteNumber>,
    cost_max: Optional<FiniteNumber>,
    ai_model: Optional<String>,
    prompt_token_min: Optional<FiniteNumber>,
    prompt_token_max: Optional<FiniteNumber>,
    completion_token_min: Optional<FiniteNumber>,
    completion_token_max: Optional<FiniteNumber>,
    status_code: Optional<String>,
    metadata: Optional<GatewayLogExportsClientUpdateRequestFiltersMetadata>,
    ai_org_model: Optional<String>,
    weighted_feedback_min: Optional<FiniteNumber>,
    weighted_feedback_max: Optional<FiniteNumber>,
    virtual_keys: Optional<String>,
    trace_id: Optional<String>,
    configs: Optional<String>,
    workspace_slug: Optional<String>,
    prompt_slug: Optional<String>,
    page_size: Optional<FiniteNumber>,
    current_page: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayLogExportsClientUpdateRequestFiltersBuilder {
    pub fn time_of_generation_min(mut self, value: String) -> Self {
        self.time_of_generation_min = Some(value);
        self
    }
    pub fn time_of_generation_max(mut self, value: String) -> Self {
        self.time_of_generation_max = Some(value);
        self
    }
    pub fn total_units_min(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total_units_min = value;
        self
    }
    pub fn total_units_max(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total_units_max = value;
        self
    }
    pub fn cost_min(mut self, value: Optional<FiniteNumber>) -> Self {
        self.cost_min = value;
        self
    }
    pub fn cost_max(mut self, value: Optional<FiniteNumber>) -> Self {
        self.cost_max = value;
        self
    }
    pub fn ai_model(mut self, value: Optional<String>) -> Self {
        self.ai_model = value;
        self
    }
    pub fn prompt_token_min(mut self, value: Optional<FiniteNumber>) -> Self {
        self.prompt_token_min = value;
        self
    }
    pub fn prompt_token_max(mut self, value: Optional<FiniteNumber>) -> Self {
        self.prompt_token_max = value;
        self
    }
    pub fn completion_token_min(mut self, value: Optional<FiniteNumber>) -> Self {
        self.completion_token_min = value;
        self
    }
    pub fn completion_token_max(mut self, value: Optional<FiniteNumber>) -> Self {
        self.completion_token_max = value;
        self
    }
    pub fn status_code(mut self, value: Optional<String>) -> Self {
        self.status_code = value;
        self
    }
    pub fn metadata(
        mut self,
        value: Optional<GatewayLogExportsClientUpdateRequestFiltersMetadata>,
    ) -> Self {
        self.metadata = value;
        self
    }
    pub fn ai_org_model(mut self, value: Optional<String>) -> Self {
        self.ai_org_model = value;
        self
    }
    pub fn weighted_feedback_min(mut self, value: Optional<FiniteNumber>) -> Self {
        self.weighted_feedback_min = value;
        self
    }
    pub fn weighted_feedback_max(mut self, value: Optional<FiniteNumber>) -> Self {
        self.weighted_feedback_max = value;
        self
    }
    pub fn virtual_keys(mut self, value: Optional<String>) -> Self {
        self.virtual_keys = value;
        self
    }
    pub fn trace_id(mut self, value: Optional<String>) -> Self {
        self.trace_id = value;
        self
    }
    pub fn configs(mut self, value: Optional<String>) -> Self {
        self.configs = value;
        self
    }
    pub fn workspace_slug(mut self, value: Optional<String>) -> Self {
        self.workspace_slug = value;
        self
    }
    pub fn prompt_slug(mut self, value: Optional<String>) -> Self {
        self.prompt_slug = value;
        self
    }
    pub fn page_size(mut self, value: Optional<FiniteNumber>) -> Self {
        self.page_size = value;
        self
    }
    pub fn current_page(mut self, value: Optional<FiniteNumber>) -> Self {
        self.current_page = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayLogExportsClientUpdateRequestFilters> {
        Ok(GatewayLogExportsClientUpdateRequestFilters {
            time_of_generation_min: self
                .time_of_generation_min
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            time_of_generation_max: self
                .time_of_generation_max
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total_units_min: self.total_units_min,
            total_units_max: self.total_units_max,
            cost_min: self.cost_min,
            cost_max: self.cost_max,
            ai_model: self.ai_model,
            prompt_token_min: self.prompt_token_min,
            prompt_token_max: self.prompt_token_max,
            completion_token_min: self.completion_token_min,
            completion_token_max: self.completion_token_max,
            status_code: self.status_code,
            metadata: self.metadata,
            ai_org_model: self.ai_org_model,
            weighted_feedback_min: self.weighted_feedback_min,
            weighted_feedback_max: self.weighted_feedback_max,
            virtual_keys: self.virtual_keys,
            trace_id: self.trace_id,
            configs: self.configs,
            workspace_slug: self.workspace_slug,
            prompt_slug: self.prompt_slug,
            page_size: self.page_size,
            current_page: self.current_page,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayLogExportsClientUpdateRequestFilters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayLogExportsClientUpdateRequestFilters::parse(value, mode)
    }
}
impl fmt::Debug for GatewayLogExportsClientUpdateRequestFiltersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayLogExportsClientUpdateRequestFiltersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayLogExportsClientUpdateRequestFilters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayLogExportsClientUpdateRequestFilters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001487`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayLogExportsClientUpdateRequestFiltersMetadata {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayLogExportsClientUpdateRequestFiltersMetadata {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayLogExportsClientUpdateRequestFiltersMetadata {
    pub fn builder() -> GatewayLogExportsClientUpdateRequestFiltersMetadataBuilder {
        GatewayLogExportsClientUpdateRequestFiltersMetadataBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001487";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayLogExportsClientUpdateRequestFiltersMetadataBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayLogExportsClientUpdateRequestFiltersMetadataBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayLogExportsClientUpdateRequestFiltersMetadata> {
        Ok(GatewayLogExportsClientUpdateRequestFiltersMetadata {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayLogExportsClientUpdateRequestFiltersMetadata> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayLogExportsClientUpdateRequestFiltersMetadata::parse(value, mode)
    }
}
impl fmt::Debug for GatewayLogExportsClientUpdateRequestFiltersMetadataBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayLogExportsClientUpdateRequestFiltersMetadataBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayLogExportsClientUpdateRequestFiltersMetadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayLogExportsClientUpdateRequestFiltersMetadata([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001378`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayLogExportsRequestedData(Sequence<String>);
impl GatewayLogExportsRequestedData {
    pub fn new(value: Sequence<String>) -> Self {
        Self(value)
    }
    pub fn as_inner(&self) -> &Sequence<String> {
        &self.0
    }
    pub fn into_inner(self) -> Sequence<String> {
        self.0
    }
}
impl fmt::Debug for GatewayLogExportsRequestedData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayLogExportsRequestedData([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006898`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayLogRecord {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "workspace_slug")]
    pub workspace_slug: String,
    #[serde(rename = "ai_model")]
    pub ai_model: String,
    #[serde(rename = "_user")]
    pub _user: String,
    #[serde(rename = "total_units")]
    pub total_units: FiniteNumber,
    #[serde(rename = "cost")]
    pub cost: FiniteNumber,
    #[serde(rename = "trace_id")]
    pub trace_id: String,
    #[serde(rename = "is_proxy_call")]
    pub is_proxy_call: FiniteNumber,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "is_success")]
    pub is_success: FiniteNumber,
    #[serde(rename = "cache_status")]
    pub cache_status: String,
    #[serde(rename = "retry_success_count")]
    pub retry_success_count: FiniteNumber,
    #[serde(rename = "mode")]
    pub mode: String,
    #[serde(rename = "last_used_option_index")]
    pub last_used_option_index: FiniteNumber,
    #[serde(rename = "response_status_code")]
    pub response_status_code: FiniteNumber,
    #[serde(rename = "request_url")]
    pub request_url: String,
    #[serde(rename = "request_method")]
    pub request_method: String,
    #[serde(rename = "ai_org")]
    pub ai_org: String,
    #[serde(rename = "api_key_id")]
    pub api_key_id: String,
    #[serde(rename = "license_id")]
    pub license_id: String,
    #[serde(rename = "log_store_file_path_format")]
    pub log_store_file_path_format: String,
    #[serde(rename = "metadataKey")]
    pub metadata_key: Vec<String>,
    #[serde(rename = "metadataValue")]
    pub metadata_value: Vec<String>,
    #[serde(rename = "prompt_slug")]
    pub prompt_slug: String,
    #[serde(rename = "feedback")]
    pub feedback: Vec<JsonValue>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayLogRecord {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "workspace_slug",
            "ai_model",
            "_user",
            "total_units",
            "cost",
            "trace_id",
            "is_proxy_call",
            "created_at",
            "is_success",
            "cache_status",
            "retry_success_count",
            "mode",
            "last_used_option_index",
            "response_status_code",
            "request_url",
            "request_method",
            "ai_org",
            "api_key_id",
            "license_id",
            "log_store_file_path_format",
            "metadataKey",
            "metadataValue",
            "prompt_slug",
            "feedback",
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
        map.serialize_entry("workspace_slug", &self.workspace_slug)?;
        map.serialize_entry("ai_model", &self.ai_model)?;
        map.serialize_entry("_user", &self._user)?;
        map.serialize_entry("total_units", &self.total_units)?;
        map.serialize_entry("cost", &self.cost)?;
        map.serialize_entry("trace_id", &self.trace_id)?;
        map.serialize_entry("is_proxy_call", &self.is_proxy_call)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("is_success", &self.is_success)?;
        map.serialize_entry("cache_status", &self.cache_status)?;
        map.serialize_entry("retry_success_count", &self.retry_success_count)?;
        map.serialize_entry("mode", &self.mode)?;
        map.serialize_entry("last_used_option_index", &self.last_used_option_index)?;
        map.serialize_entry("response_status_code", &self.response_status_code)?;
        map.serialize_entry("request_url", &self.request_url)?;
        map.serialize_entry("request_method", &self.request_method)?;
        map.serialize_entry("ai_org", &self.ai_org)?;
        map.serialize_entry("api_key_id", &self.api_key_id)?;
        map.serialize_entry("license_id", &self.license_id)?;
        map.serialize_entry(
            "log_store_file_path_format",
            &self.log_store_file_path_format,
        )?;
        map.serialize_entry("metadataKey", &self.metadata_key)?;
        map.serialize_entry("metadataValue", &self.metadata_value)?;
        map.serialize_entry("prompt_slug", &self.prompt_slug)?;
        map.serialize_entry("feedback", &self.feedback)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayLogRecord {
    pub fn builder() -> GatewayLogRecordBuilder {
        GatewayLogRecordBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006898";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayLogRecordBuilder {
    id: Option<String>,
    workspace_slug: Option<String>,
    ai_model: Option<String>,
    _user: Option<String>,
    total_units: Option<FiniteNumber>,
    cost: Option<FiniteNumber>,
    trace_id: Option<String>,
    is_proxy_call: Option<FiniteNumber>,
    created_at: Option<String>,
    is_success: Option<FiniteNumber>,
    cache_status: Option<String>,
    retry_success_count: Option<FiniteNumber>,
    mode: Option<String>,
    last_used_option_index: Option<FiniteNumber>,
    response_status_code: Option<FiniteNumber>,
    request_url: Option<String>,
    request_method: Option<String>,
    ai_org: Option<String>,
    api_key_id: Option<String>,
    license_id: Option<String>,
    log_store_file_path_format: Option<String>,
    metadata_key: Option<Vec<String>>,
    metadata_value: Option<Vec<String>>,
    prompt_slug: Option<String>,
    feedback: Option<Vec<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayLogRecordBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn workspace_slug(mut self, value: String) -> Self {
        self.workspace_slug = Some(value);
        self
    }
    pub fn ai_model(mut self, value: String) -> Self {
        self.ai_model = Some(value);
        self
    }
    pub fn _user(mut self, value: String) -> Self {
        self._user = Some(value);
        self
    }
    pub fn total_units(mut self, value: FiniteNumber) -> Self {
        self.total_units = Some(value);
        self
    }
    pub fn cost(mut self, value: FiniteNumber) -> Self {
        self.cost = Some(value);
        self
    }
    pub fn trace_id(mut self, value: String) -> Self {
        self.trace_id = Some(value);
        self
    }
    pub fn is_proxy_call(mut self, value: FiniteNumber) -> Self {
        self.is_proxy_call = Some(value);
        self
    }
    pub fn created_at(mut self, value: String) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn is_success(mut self, value: FiniteNumber) -> Self {
        self.is_success = Some(value);
        self
    }
    pub fn cache_status(mut self, value: String) -> Self {
        self.cache_status = Some(value);
        self
    }
    pub fn retry_success_count(mut self, value: FiniteNumber) -> Self {
        self.retry_success_count = Some(value);
        self
    }
    pub fn mode(mut self, value: String) -> Self {
        self.mode = Some(value);
        self
    }
    pub fn last_used_option_index(mut self, value: FiniteNumber) -> Self {
        self.last_used_option_index = Some(value);
        self
    }
    pub fn response_status_code(mut self, value: FiniteNumber) -> Self {
        self.response_status_code = Some(value);
        self
    }
    pub fn request_url(mut self, value: String) -> Self {
        self.request_url = Some(value);
        self
    }
    pub fn request_method(mut self, value: String) -> Self {
        self.request_method = Some(value);
        self
    }
    pub fn ai_org(mut self, value: String) -> Self {
        self.ai_org = Some(value);
        self
    }
    pub fn api_key_id(mut self, value: String) -> Self {
        self.api_key_id = Some(value);
        self
    }
    pub fn license_id(mut self, value: String) -> Self {
        self.license_id = Some(value);
        self
    }
    pub fn log_store_file_path_format(mut self, value: String) -> Self {
        self.log_store_file_path_format = Some(value);
        self
    }
    pub fn metadata_key(mut self, value: Vec<String>) -> Self {
        self.metadata_key = Some(value);
        self
    }
    pub fn metadata_value(mut self, value: Vec<String>) -> Self {
        self.metadata_value = Some(value);
        self
    }
    pub fn prompt_slug(mut self, value: String) -> Self {
        self.prompt_slug = Some(value);
        self
    }
    pub fn feedback(mut self, value: Vec<JsonValue>) -> Self {
        self.feedback = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayLogRecord> {
        Ok(GatewayLogRecord {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            workspace_slug: self
                .workspace_slug
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            ai_model: self
                .ai_model
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            _user: self
                ._user
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total_units: self
                .total_units
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            cost: self
                .cost
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            trace_id: self
                .trace_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            is_proxy_call: self
                .is_proxy_call
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            is_success: self
                .is_success
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            cache_status: self
                .cache_status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            retry_success_count: self
                .retry_success_count
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            mode: self
                .mode
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            last_used_option_index: self
                .last_used_option_index
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            response_status_code: self
                .response_status_code
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            request_url: self
                .request_url
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            request_method: self
                .request_method
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            ai_org: self
                .ai_org
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            api_key_id: self
                .api_key_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            license_id: self
                .license_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            log_store_file_path_format: self
                .log_store_file_path_format
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            metadata_key: self
                .metadata_key
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            metadata_value: self
                .metadata_value
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            prompt_slug: self
                .prompt_slug
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            feedback: self
                .feedback
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<GatewayLogRecord> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayLogRecord::parse(value, mode)
    }
}
impl fmt::Debug for GatewayLogRecordBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayLogRecordBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayLogRecord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayLogRecord([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006928`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayLogsResponse {
    #[serde(rename = "success")]
    pub success: bool,
    #[serde(rename = "data")]
    pub data: GatewayLogsResponseData,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayLogsResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["success", "data"];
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
        map.serialize_entry("success", &self.success)?;
        map.serialize_entry("data", &self.data)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayLogsResponse {
    pub fn builder() -> GatewayLogsResponseBuilder {
        GatewayLogsResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006928";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayLogsResponseBuilder {
    success: Option<bool>,
    data: Option<GatewayLogsResponseData>,
    extensions: Extensions<JsonValue>,
}
impl GatewayLogsResponseBuilder {
    pub fn success(mut self, value: bool) -> Self {
        self.success = Some(value);
        self
    }
    pub fn data(mut self, value: GatewayLogsResponseData) -> Self {
        self.data = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayLogsResponse> {
        Ok(GatewayLogsResponse {
            success: self
                .success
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
    ) -> crate::Result<GatewayLogsResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayLogsResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayLogsResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayLogsResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayLogsResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayLogsResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006931`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayLogsResponseData {
    #[serde(rename = "records")]
    pub records: Vec<GatewayLogRecord>,
    #[serde(rename = "total")]
    pub total: FiniteNumber,
    #[serde(rename = "capturedTotal")]
    pub captured_total: FiniteNumber,
    #[serde(rename = "isQuotaExceeded")]
    pub is_quota_exceeded: bool,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayLogsResponseData {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["records", "total", "capturedTotal", "isQuotaExceeded"];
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
        map.serialize_entry("records", &self.records)?;
        map.serialize_entry("total", &self.total)?;
        map.serialize_entry("capturedTotal", &self.captured_total)?;
        map.serialize_entry("isQuotaExceeded", &self.is_quota_exceeded)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayLogsResponseData {
    pub fn builder() -> GatewayLogsResponseDataBuilder {
        GatewayLogsResponseDataBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006931";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayLogsResponseDataBuilder {
    records: Option<Vec<GatewayLogRecord>>,
    total: Option<FiniteNumber>,
    captured_total: Option<FiniteNumber>,
    is_quota_exceeded: Option<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayLogsResponseDataBuilder {
    pub fn records(mut self, value: Vec<GatewayLogRecord>) -> Self {
        self.records = Some(value);
        self
    }
    pub fn total(mut self, value: FiniteNumber) -> Self {
        self.total = Some(value);
        self
    }
    pub fn captured_total(mut self, value: FiniteNumber) -> Self {
        self.captured_total = Some(value);
        self
    }
    pub fn is_quota_exceeded(mut self, value: bool) -> Self {
        self.is_quota_exceeded = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayLogsResponseData> {
        Ok(GatewayLogsResponseData {
            records: self
                .records
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total: self
                .total
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            captured_total: self
                .captured_total
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            is_quota_exceeded: self
                .is_quota_exceeded
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayLogsResponseData> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayLogsResponseData::parse(value, mode)
    }
}
impl fmt::Debug for GatewayLogsResponseDataBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayLogsResponseDataBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayLogsResponseData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayLogsResponseData([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006424`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayMcpAuthType(String);
impl GatewayMcpAuthType {
    pub fn new(value: String) -> Self {
        Self(value)
    }
    pub fn as_inner(&self) -> &String {
        &self.0
    }
    pub fn into_inner(self) -> String {
        self.0
    }
}
impl fmt::Debug for GatewayMcpAuthType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpAuthType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001748`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayMcpIntegrationWorkspaceItem {
    #[serde(rename = "id", default)]
    pub id: Optional<String>,
    #[serde(rename = "enabled", default)]
    pub enabled: Optional<bool>,
    #[serde(rename = "status", default)]
    pub status: Optional<String>,
    #[serde(rename = "created_at", default)]
    pub created_at: Optional<String>,
    #[serde(rename = "last_updated_at", default)]
    pub last_updated_at: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayMcpIntegrationWorkspaceItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "enabled", "status", "created_at", "last_updated_at"];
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
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        if !self.enabled.is_unset() {
            map.serialize_entry("enabled", &self.enabled)?;
        }
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        if !self.created_at.is_unset() {
            map.serialize_entry("created_at", &self.created_at)?;
        }
        if !self.last_updated_at.is_unset() {
            map.serialize_entry("last_updated_at", &self.last_updated_at)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMcpIntegrationWorkspaceItem {
    pub fn builder() -> GatewayMcpIntegrationWorkspaceItemBuilder {
        GatewayMcpIntegrationWorkspaceItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001748";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpIntegrationWorkspaceItemBuilder {
    id: Optional<String>,
    enabled: Optional<bool>,
    status: Optional<String>,
    created_at: Optional<String>,
    last_updated_at: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpIntegrationWorkspaceItemBuilder {
    pub fn id(mut self, value: Optional<String>) -> Self {
        self.id = value;
        self
    }
    pub fn enabled(mut self, value: Optional<bool>) -> Self {
        self.enabled = value;
        self
    }
    pub fn status(mut self, value: Optional<String>) -> Self {
        self.status = value;
        self
    }
    pub fn created_at(mut self, value: Optional<String>) -> Self {
        self.created_at = value;
        self
    }
    pub fn last_updated_at(mut self, value: Optional<String>) -> Self {
        self.last_updated_at = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayMcpIntegrationWorkspaceItem> {
        Ok(GatewayMcpIntegrationWorkspaceItem {
            id: self.id,
            enabled: self.enabled,
            status: self.status,
            created_at: self.created_at,
            last_updated_at: self.last_updated_at,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpIntegrationWorkspaceItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpIntegrationWorkspaceItem::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpIntegrationWorkspaceItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpIntegrationWorkspaceItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayMcpIntegrationWorkspaceItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpIntegrationWorkspaceItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001770`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayMcpIntegrationWorkspacesLegacyResponse {
    #[serde(rename = "workspaces", default)]
    pub workspaces: Optional<Vec<GatewayMcpIntegrationWorkspaceItem>>,
    #[serde(rename = "global_workspace_access", default)]
    pub global_workspace_access:
        Patch<GatewayMcpIntegrationWorkspacesLegacyResponseGlobalWorkspaceAccess>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayMcpIntegrationWorkspacesLegacyResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["workspaces", "global_workspace_access"];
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
        if !self.workspaces.is_unset() {
            map.serialize_entry("workspaces", &self.workspaces)?;
        }
        if !self.global_workspace_access.is_unset() {
            map.serialize_entry("global_workspace_access", &self.global_workspace_access)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMcpIntegrationWorkspacesLegacyResponse {
    pub fn builder() -> GatewayMcpIntegrationWorkspacesLegacyResponseBuilder {
        GatewayMcpIntegrationWorkspacesLegacyResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001770";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpIntegrationWorkspacesLegacyResponseBuilder {
    workspaces: Optional<Vec<GatewayMcpIntegrationWorkspaceItem>>,
    global_workspace_access:
        Patch<GatewayMcpIntegrationWorkspacesLegacyResponseGlobalWorkspaceAccess>,
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpIntegrationWorkspacesLegacyResponseBuilder {
    pub fn workspaces(mut self, value: Optional<Vec<GatewayMcpIntegrationWorkspaceItem>>) -> Self {
        self.workspaces = value;
        self
    }
    pub fn global_workspace_access(
        mut self,
        value: Patch<GatewayMcpIntegrationWorkspacesLegacyResponseGlobalWorkspaceAccess>,
    ) -> Self {
        self.global_workspace_access = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayMcpIntegrationWorkspacesLegacyResponse> {
        Ok(GatewayMcpIntegrationWorkspacesLegacyResponse {
            workspaces: self.workspaces,
            global_workspace_access: self.global_workspace_access,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpIntegrationWorkspacesLegacyResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpIntegrationWorkspacesLegacyResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpIntegrationWorkspacesLegacyResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpIntegrationWorkspacesLegacyResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayMcpIntegrationWorkspacesLegacyResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpIntegrationWorkspacesLegacyResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001776`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayMcpIntegrationWorkspacesLegacyResponseGlobalWorkspaceAccess {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayMcpIntegrationWorkspacesLegacyResponseGlobalWorkspaceAccess {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMcpIntegrationWorkspacesLegacyResponseGlobalWorkspaceAccess {
    pub fn builder() -> GatewayMcpIntegrationWorkspacesLegacyResponseGlobalWorkspaceAccessBuilder {
        GatewayMcpIntegrationWorkspacesLegacyResponseGlobalWorkspaceAccessBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001776";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpIntegrationWorkspacesLegacyResponseGlobalWorkspaceAccessBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpIntegrationWorkspacesLegacyResponseGlobalWorkspaceAccessBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayMcpIntegrationWorkspacesLegacyResponseGlobalWorkspaceAccess> {
        Ok(
            GatewayMcpIntegrationWorkspacesLegacyResponseGlobalWorkspaceAccess {
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpIntegrationWorkspacesLegacyResponseGlobalWorkspaceAccess> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpIntegrationWorkspacesLegacyResponseGlobalWorkspaceAccess::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpIntegrationWorkspacesLegacyResponseGlobalWorkspaceAccessBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayMcpIntegrationWorkspacesLegacyResponseGlobalWorkspaceAccessBuilder([REDACTED])",
        )
    }
}
impl fmt::Debug for GatewayMcpIntegrationWorkspacesLegacyResponseGlobalWorkspaceAccess {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayMcpIntegrationWorkspacesLegacyResponseGlobalWorkspaceAccess([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s001760`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayMcpIntegrationWorkspacesListResponse {
    #[serde(rename = "data", default)]
    pub data: Optional<Vec<GatewayMcpIntegrationWorkspaceItem>>,
    #[serde(rename = "global_workspace_access", default)]
    pub global_workspace_access:
        Patch<GatewayMcpIntegrationWorkspacesListResponseGlobalWorkspaceAccess>,
    #[serde(rename = "total", default)]
    pub total: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayMcpIntegrationWorkspacesListResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["data", "global_workspace_access", "total"];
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
        if !self.global_workspace_access.is_unset() {
            map.serialize_entry("global_workspace_access", &self.global_workspace_access)?;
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
impl GatewayMcpIntegrationWorkspacesListResponse {
    pub fn builder() -> GatewayMcpIntegrationWorkspacesListResponseBuilder {
        GatewayMcpIntegrationWorkspacesListResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001760";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpIntegrationWorkspacesListResponseBuilder {
    data: Optional<Vec<GatewayMcpIntegrationWorkspaceItem>>,
    global_workspace_access:
        Patch<GatewayMcpIntegrationWorkspacesListResponseGlobalWorkspaceAccess>,
    total: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpIntegrationWorkspacesListResponseBuilder {
    pub fn data(mut self, value: Optional<Vec<GatewayMcpIntegrationWorkspaceItem>>) -> Self {
        self.data = value;
        self
    }
    pub fn global_workspace_access(
        mut self,
        value: Patch<GatewayMcpIntegrationWorkspacesListResponseGlobalWorkspaceAccess>,
    ) -> Self {
        self.global_workspace_access = value;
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
    pub fn build(self) -> crate::Result<GatewayMcpIntegrationWorkspacesListResponse> {
        Ok(GatewayMcpIntegrationWorkspacesListResponse {
            data: self.data,
            global_workspace_access: self.global_workspace_access,
            total: self.total,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpIntegrationWorkspacesListResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpIntegrationWorkspacesListResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpIntegrationWorkspacesListResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpIntegrationWorkspacesListResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayMcpIntegrationWorkspacesListResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpIntegrationWorkspacesListResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001766`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayMcpIntegrationWorkspacesListResponseGlobalWorkspaceAccess {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayMcpIntegrationWorkspacesListResponseGlobalWorkspaceAccess {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMcpIntegrationWorkspacesListResponseGlobalWorkspaceAccess {
    pub fn builder() -> GatewayMcpIntegrationWorkspacesListResponseGlobalWorkspaceAccessBuilder {
        GatewayMcpIntegrationWorkspacesListResponseGlobalWorkspaceAccessBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001766";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpIntegrationWorkspacesListResponseGlobalWorkspaceAccessBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpIntegrationWorkspacesListResponseGlobalWorkspaceAccessBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayMcpIntegrationWorkspacesListResponseGlobalWorkspaceAccess> {
        Ok(
            GatewayMcpIntegrationWorkspacesListResponseGlobalWorkspaceAccess {
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpIntegrationWorkspacesListResponseGlobalWorkspaceAccess> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpIntegrationWorkspacesListResponseGlobalWorkspaceAccess::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpIntegrationWorkspacesListResponseGlobalWorkspaceAccessBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayMcpIntegrationWorkspacesListResponseGlobalWorkspaceAccessBuilder([REDACTED])",
        )
    }
}
impl fmt::Debug for GatewayMcpIntegrationWorkspacesListResponseGlobalWorkspaceAccess {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpIntegrationWorkspacesListResponseGlobalWorkspaceAccess([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s_pk8e5_mcp_integrations_list_options`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayMcpIntegrationsClientListOptions {
    #[serde(rename = "organisation_id", default)]
    pub organisation_id: Optional<String>,
    #[serde(rename = "type", default)]
    pub r#type: Optional<GatewayMcpIntegrationsClientListOptionsType>,
    #[serde(rename = "workspace_id", default)]
    pub workspace_id: Optional<String>,
    #[serde(rename = "page_size", default)]
    pub page_size: Optional<FiniteNumber>,
    #[serde(rename = "current_page", default)]
    pub current_page: Optional<FiniteNumber>,
    #[serde(rename = "search", default)]
    pub search: Optional<String>,
    #[serde(rename = "tags", default)]
    pub tags: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayMcpIntegrationsClientListOptions {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "organisation_id",
            "type",
            "workspace_id",
            "page_size",
            "current_page",
            "search",
            "tags",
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
        if !self.organisation_id.is_unset() {
            map.serialize_entry("organisation_id", &self.organisation_id)?;
        }
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        if !self.workspace_id.is_unset() {
            map.serialize_entry("workspace_id", &self.workspace_id)?;
        }
        if !self.page_size.is_unset() {
            map.serialize_entry("page_size", &self.page_size)?;
        }
        if !self.current_page.is_unset() {
            map.serialize_entry("current_page", &self.current_page)?;
        }
        if !self.search.is_unset() {
            map.serialize_entry("search", &self.search)?;
        }
        if !self.tags.is_unset() {
            map.serialize_entry("tags", &self.tags)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMcpIntegrationsClientListOptions {
    pub fn builder() -> GatewayMcpIntegrationsClientListOptionsBuilder {
        GatewayMcpIntegrationsClientListOptionsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pk8e5_mcp_integrations_list_options";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpIntegrationsClientListOptionsBuilder {
    organisation_id: Optional<String>,
    r#type: Optional<GatewayMcpIntegrationsClientListOptionsType>,
    workspace_id: Optional<String>,
    page_size: Optional<FiniteNumber>,
    current_page: Optional<FiniteNumber>,
    search: Optional<String>,
    tags: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpIntegrationsClientListOptionsBuilder {
    pub fn organisation_id(mut self, value: Optional<String>) -> Self {
        self.organisation_id = value;
        self
    }
    pub fn r#type(mut self, value: Optional<GatewayMcpIntegrationsClientListOptionsType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn workspace_id(mut self, value: Optional<String>) -> Self {
        self.workspace_id = value;
        self
    }
    pub fn page_size(mut self, value: Optional<FiniteNumber>) -> Self {
        self.page_size = value;
        self
    }
    pub fn current_page(mut self, value: Optional<FiniteNumber>) -> Self {
        self.current_page = value;
        self
    }
    pub fn search(mut self, value: Optional<String>) -> Self {
        self.search = value;
        self
    }
    pub fn tags(mut self, value: Optional<String>) -> Self {
        self.tags = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayMcpIntegrationsClientListOptions> {
        Ok(GatewayMcpIntegrationsClientListOptions {
            organisation_id: self.organisation_id,
            r#type: self.r#type,
            workspace_id: self.workspace_id,
            page_size: self.page_size,
            current_page: self.current_page,
            search: self.search,
            tags: self.tags,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpIntegrationsClientListOptions> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpIntegrationsClientListOptions::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpIntegrationsClientListOptionsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpIntegrationsClientListOptionsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayMcpIntegrationsClientListOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpIntegrationsClientListOptions([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s_pk8e5_integration_type`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayMcpIntegrationsClientListOptionsType {
    Workspace,
    Organisation,
    All,
    Unknown(String),
}
impl GatewayMcpIntegrationsClientListOptionsType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Workspace => "workspace",
            Self::Organisation => "organisation",
            Self::All => "all",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayMcpIntegrationsClientListOptionsType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayMcpIntegrationsClientListOptionsType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "workspace" => Self::Workspace,
            "organisation" => Self::Organisation,
            "all" => Self::All,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayMcpIntegrationsClientListOptionsType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpIntegrationsClientListOptionsType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000786`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct GatewayMcpServer {
    pub id: Optional<String>,
    pub slug: Optional<String>,
    pub name: Optional<String>,
    pub status: Optional<String>,
    pub description: Patch<String>,
    pub created_at: Optional<String>,
    pub mcp_integration_id: Optional<String>,
    pub mcp_integration_details: Patch<GatewayMcpServerMcpIntegrationDetails>,
    pub workspace_id: Patch<String>,
    pub tags: Patch<TypedMap<String>>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for GatewayMcpServer {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut tags: Patch<TypedMap<String>> = Default::default();
        if let Some(value) = raw.remove("tags") {
            match crate::json_decode::from_value::<Patch<TypedMap<String>>>(value.clone()) {
                Ok(value) => tags = value,
                Err(_) => {
                    raw.insert("tags".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "id", default)]
            id: Optional<String>,
            #[serde(rename = "slug", default)]
            slug: Optional<String>,
            #[serde(rename = "name", default)]
            name: Optional<String>,
            #[serde(rename = "status", default)]
            status: Optional<String>,
            #[serde(rename = "description", default)]
            description: Patch<String>,
            #[serde(rename = "created_at", default)]
            created_at: Optional<String>,
            #[serde(rename = "mcp_integration_id", default)]
            mcp_integration_id: Optional<String>,
            #[serde(rename = "mcp_integration_details", default)]
            mcp_integration_details: Patch<GatewayMcpServerMcpIntegrationDetails>,
            #[serde(rename = "workspace_id", default)]
            workspace_id: Patch<String>,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            id: baseline.id,
            slug: baseline.slug,
            name: baseline.name,
            status: baseline.status,
            description: baseline.description,
            created_at: baseline.created_at,
            mcp_integration_id: baseline.mcp_integration_id,
            mcp_integration_details: baseline.mcp_integration_details,
            workspace_id: baseline.workspace_id,
            tags,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for GatewayMcpServer {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "slug",
            "name",
            "status",
            "description",
            "created_at",
            "mcp_integration_id",
            "mcp_integration_details",
            "workspace_id",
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
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        if !self.slug.is_unset() {
            map.serialize_entry("slug", &self.slug)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.created_at.is_unset() {
            map.serialize_entry("created_at", &self.created_at)?;
        }
        if !self.mcp_integration_id.is_unset() {
            map.serialize_entry("mcp_integration_id", &self.mcp_integration_id)?;
        }
        if !self.mcp_integration_details.is_unset() {
            map.serialize_entry("mcp_integration_details", &self.mcp_integration_details)?;
        }
        if !self.workspace_id.is_unset() {
            map.serialize_entry("workspace_id", &self.workspace_id)?;
        }
        if !self.tags.is_unset() {
            map.serialize_entry("tags", &self.tags)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "tags" && !self.tags.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMcpServer {
    pub fn builder() -> GatewayMcpServerBuilder {
        GatewayMcpServerBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000786";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpServerBuilder {
    id: Optional<String>,
    slug: Optional<String>,
    name: Optional<String>,
    status: Optional<String>,
    description: Patch<String>,
    created_at: Optional<String>,
    mcp_integration_id: Optional<String>,
    mcp_integration_details: Patch<GatewayMcpServerMcpIntegrationDetails>,
    workspace_id: Patch<String>,
    tags: Patch<TypedMap<String>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpServerBuilder {
    pub fn id(mut self, value: Optional<String>) -> Self {
        self.id = value;
        self
    }
    pub fn slug(mut self, value: Optional<String>) -> Self {
        self.slug = value;
        self
    }
    pub fn name(mut self, value: Optional<String>) -> Self {
        self.name = value;
        self
    }
    pub fn status(mut self, value: Optional<String>) -> Self {
        self.status = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn created_at(mut self, value: Optional<String>) -> Self {
        self.created_at = value;
        self
    }
    pub fn mcp_integration_id(mut self, value: Optional<String>) -> Self {
        self.mcp_integration_id = value;
        self
    }
    pub fn mcp_integration_details(
        mut self,
        value: Patch<GatewayMcpServerMcpIntegrationDetails>,
    ) -> Self {
        self.mcp_integration_details = value;
        self
    }
    pub fn workspace_id(mut self, value: Patch<String>) -> Self {
        self.workspace_id = value;
        self
    }
    pub fn tags(mut self, value: Patch<TypedMap<String>>) -> Self {
        self.tags = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayMcpServer> {
        Ok(GatewayMcpServer {
            id: self.id,
            slug: self.slug,
            name: self.name,
            status: self.status,
            description: self.description,
            created_at: self.created_at,
            mcp_integration_id: self.mcp_integration_id,
            mcp_integration_details: self.mcp_integration_details,
            workspace_id: self.workspace_id,
            tags: self.tags,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<GatewayMcpServer> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpServer::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpServerBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayMcpServer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServer([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000963`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayMcpServerCapabilitiesBulkUpdateResponse {
    #[serde(rename = "success", default)]
    pub success: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayMcpServerCapabilitiesBulkUpdateResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["success"];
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
        if !self.success.is_unset() {
            map.serialize_entry("success", &self.success)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMcpServerCapabilitiesBulkUpdateResponse {
    pub fn builder() -> GatewayMcpServerCapabilitiesBulkUpdateResponseBuilder {
        GatewayMcpServerCapabilitiesBulkUpdateResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000963";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpServerCapabilitiesBulkUpdateResponseBuilder {
    success: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpServerCapabilitiesBulkUpdateResponseBuilder {
    pub fn success(mut self, value: Optional<bool>) -> Self {
        self.success = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayMcpServerCapabilitiesBulkUpdateResponse> {
        Ok(GatewayMcpServerCapabilitiesBulkUpdateResponse {
            success: self.success,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpServerCapabilitiesBulkUpdateResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpServerCapabilitiesBulkUpdateResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpServerCapabilitiesBulkUpdateResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerCapabilitiesBulkUpdateResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayMcpServerCapabilitiesBulkUpdateResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerCapabilitiesBulkUpdateResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000916`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayMcpServerCapabilitiesCounts {
    #[serde(rename = "tools", default)]
    pub tools: Optional<GatewayMcpServerCapabilitiesCountsTools>,
    #[serde(rename = "prompts", default)]
    pub prompts: Optional<GatewayMcpServerCapabilitiesCountsPrompts>,
    #[serde(rename = "resources", default)]
    pub resources: Optional<GatewayMcpServerCapabilitiesCountsResources>,
    #[serde(rename = "resource_templates", default)]
    pub resource_templates: Optional<GatewayMcpServerCapabilitiesCountsResourceTemplates>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayMcpServerCapabilitiesCounts {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["tools", "prompts", "resources", "resource_templates"];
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
        if !self.tools.is_unset() {
            map.serialize_entry("tools", &self.tools)?;
        }
        if !self.prompts.is_unset() {
            map.serialize_entry("prompts", &self.prompts)?;
        }
        if !self.resources.is_unset() {
            map.serialize_entry("resources", &self.resources)?;
        }
        if !self.resource_templates.is_unset() {
            map.serialize_entry("resource_templates", &self.resource_templates)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMcpServerCapabilitiesCounts {
    pub fn builder() -> GatewayMcpServerCapabilitiesCountsBuilder {
        GatewayMcpServerCapabilitiesCountsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000916";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpServerCapabilitiesCountsBuilder {
    tools: Optional<GatewayMcpServerCapabilitiesCountsTools>,
    prompts: Optional<GatewayMcpServerCapabilitiesCountsPrompts>,
    resources: Optional<GatewayMcpServerCapabilitiesCountsResources>,
    resource_templates: Optional<GatewayMcpServerCapabilitiesCountsResourceTemplates>,
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpServerCapabilitiesCountsBuilder {
    pub fn tools(mut self, value: Optional<GatewayMcpServerCapabilitiesCountsTools>) -> Self {
        self.tools = value;
        self
    }
    pub fn prompts(mut self, value: Optional<GatewayMcpServerCapabilitiesCountsPrompts>) -> Self {
        self.prompts = value;
        self
    }
    pub fn resources(
        mut self,
        value: Optional<GatewayMcpServerCapabilitiesCountsResources>,
    ) -> Self {
        self.resources = value;
        self
    }
    pub fn resource_templates(
        mut self,
        value: Optional<GatewayMcpServerCapabilitiesCountsResourceTemplates>,
    ) -> Self {
        self.resource_templates = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayMcpServerCapabilitiesCounts> {
        Ok(GatewayMcpServerCapabilitiesCounts {
            tools: self.tools,
            prompts: self.prompts,
            resources: self.resources,
            resource_templates: self.resource_templates,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpServerCapabilitiesCounts> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpServerCapabilitiesCounts::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpServerCapabilitiesCountsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerCapabilitiesCountsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayMcpServerCapabilitiesCounts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerCapabilitiesCounts([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000926`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayMcpServerCapabilitiesCountsPrompts {
    #[serde(rename = "total", default)]
    pub total: Optional<FiniteNumber>,
    #[serde(rename = "enabled", default)]
    pub enabled: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayMcpServerCapabilitiesCountsPrompts {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["total", "enabled"];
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
        if !self.total.is_unset() {
            map.serialize_entry("total", &self.total)?;
        }
        if !self.enabled.is_unset() {
            map.serialize_entry("enabled", &self.enabled)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMcpServerCapabilitiesCountsPrompts {
    pub fn builder() -> GatewayMcpServerCapabilitiesCountsPromptsBuilder {
        GatewayMcpServerCapabilitiesCountsPromptsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000926";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpServerCapabilitiesCountsPromptsBuilder {
    total: Optional<FiniteNumber>,
    enabled: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpServerCapabilitiesCountsPromptsBuilder {
    pub fn total(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total = value;
        self
    }
    pub fn enabled(mut self, value: Optional<FiniteNumber>) -> Self {
        self.enabled = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayMcpServerCapabilitiesCountsPrompts> {
        Ok(GatewayMcpServerCapabilitiesCountsPrompts {
            total: self.total,
            enabled: self.enabled,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpServerCapabilitiesCountsPrompts> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpServerCapabilitiesCountsPrompts::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpServerCapabilitiesCountsPromptsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerCapabilitiesCountsPromptsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayMcpServerCapabilitiesCountsPrompts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerCapabilitiesCountsPrompts([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000940`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayMcpServerCapabilitiesCountsResourceTemplates {
    #[serde(rename = "total", default)]
    pub total: Optional<FiniteNumber>,
    #[serde(rename = "enabled", default)]
    pub enabled: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayMcpServerCapabilitiesCountsResourceTemplates {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["total", "enabled"];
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
        if !self.total.is_unset() {
            map.serialize_entry("total", &self.total)?;
        }
        if !self.enabled.is_unset() {
            map.serialize_entry("enabled", &self.enabled)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMcpServerCapabilitiesCountsResourceTemplates {
    pub fn builder() -> GatewayMcpServerCapabilitiesCountsResourceTemplatesBuilder {
        GatewayMcpServerCapabilitiesCountsResourceTemplatesBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000940";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpServerCapabilitiesCountsResourceTemplatesBuilder {
    total: Optional<FiniteNumber>,
    enabled: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpServerCapabilitiesCountsResourceTemplatesBuilder {
    pub fn total(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total = value;
        self
    }
    pub fn enabled(mut self, value: Optional<FiniteNumber>) -> Self {
        self.enabled = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayMcpServerCapabilitiesCountsResourceTemplates> {
        Ok(GatewayMcpServerCapabilitiesCountsResourceTemplates {
            total: self.total,
            enabled: self.enabled,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpServerCapabilitiesCountsResourceTemplates> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpServerCapabilitiesCountsResourceTemplates::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpServerCapabilitiesCountsResourceTemplatesBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerCapabilitiesCountsResourceTemplatesBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayMcpServerCapabilitiesCountsResourceTemplates {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerCapabilitiesCountsResourceTemplates([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000933`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayMcpServerCapabilitiesCountsResources {
    #[serde(rename = "total", default)]
    pub total: Optional<FiniteNumber>,
    #[serde(rename = "enabled", default)]
    pub enabled: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayMcpServerCapabilitiesCountsResources {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["total", "enabled"];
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
        if !self.total.is_unset() {
            map.serialize_entry("total", &self.total)?;
        }
        if !self.enabled.is_unset() {
            map.serialize_entry("enabled", &self.enabled)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMcpServerCapabilitiesCountsResources {
    pub fn builder() -> GatewayMcpServerCapabilitiesCountsResourcesBuilder {
        GatewayMcpServerCapabilitiesCountsResourcesBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000933";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpServerCapabilitiesCountsResourcesBuilder {
    total: Optional<FiniteNumber>,
    enabled: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpServerCapabilitiesCountsResourcesBuilder {
    pub fn total(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total = value;
        self
    }
    pub fn enabled(mut self, value: Optional<FiniteNumber>) -> Self {
        self.enabled = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayMcpServerCapabilitiesCountsResources> {
        Ok(GatewayMcpServerCapabilitiesCountsResources {
            total: self.total,
            enabled: self.enabled,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpServerCapabilitiesCountsResources> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpServerCapabilitiesCountsResources::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpServerCapabilitiesCountsResourcesBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerCapabilitiesCountsResourcesBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayMcpServerCapabilitiesCountsResources {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerCapabilitiesCountsResources([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000919`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayMcpServerCapabilitiesCountsTools {
    #[serde(rename = "total", default)]
    pub total: Optional<FiniteNumber>,
    #[serde(rename = "enabled", default)]
    pub enabled: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayMcpServerCapabilitiesCountsTools {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["total", "enabled"];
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
        if !self.total.is_unset() {
            map.serialize_entry("total", &self.total)?;
        }
        if !self.enabled.is_unset() {
            map.serialize_entry("enabled", &self.enabled)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMcpServerCapabilitiesCountsTools {
    pub fn builder() -> GatewayMcpServerCapabilitiesCountsToolsBuilder {
        GatewayMcpServerCapabilitiesCountsToolsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000919";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpServerCapabilitiesCountsToolsBuilder {
    total: Optional<FiniteNumber>,
    enabled: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpServerCapabilitiesCountsToolsBuilder {
    pub fn total(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total = value;
        self
    }
    pub fn enabled(mut self, value: Optional<FiniteNumber>) -> Self {
        self.enabled = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayMcpServerCapabilitiesCountsTools> {
        Ok(GatewayMcpServerCapabilitiesCountsTools {
            total: self.total,
            enabled: self.enabled,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpServerCapabilitiesCountsTools> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpServerCapabilitiesCountsTools::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpServerCapabilitiesCountsToolsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerCapabilitiesCountsToolsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayMcpServerCapabilitiesCountsTools {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerCapabilitiesCountsTools([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000946`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayMcpServerCapabilitiesListResponse {
    #[serde(rename = "data", default)]
    pub data: Optional<Vec<GatewayMcpServerCapabilityItem>>,
    #[serde(rename = "counts", default)]
    pub counts: Optional<GatewayMcpServerCapabilitiesCounts>,
    #[serde(rename = "total", default)]
    pub total: Optional<FiniteNumber>,
    #[serde(rename = "has_more", default)]
    pub has_more: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayMcpServerCapabilitiesListResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["data", "counts", "total", "has_more"];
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
        if !self.counts.is_unset() {
            map.serialize_entry("counts", &self.counts)?;
        }
        if !self.total.is_unset() {
            map.serialize_entry("total", &self.total)?;
        }
        if !self.has_more.is_unset() {
            map.serialize_entry("has_more", &self.has_more)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMcpServerCapabilitiesListResponse {
    pub fn builder() -> GatewayMcpServerCapabilitiesListResponseBuilder {
        GatewayMcpServerCapabilitiesListResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000946";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpServerCapabilitiesListResponseBuilder {
    data: Optional<Vec<GatewayMcpServerCapabilityItem>>,
    counts: Optional<GatewayMcpServerCapabilitiesCounts>,
    total: Optional<FiniteNumber>,
    has_more: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpServerCapabilitiesListResponseBuilder {
    pub fn data(mut self, value: Optional<Vec<GatewayMcpServerCapabilityItem>>) -> Self {
        self.data = value;
        self
    }
    pub fn counts(mut self, value: Optional<GatewayMcpServerCapabilitiesCounts>) -> Self {
        self.counts = value;
        self
    }
    pub fn total(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total = value;
        self
    }
    pub fn has_more(mut self, value: Optional<bool>) -> Self {
        self.has_more = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayMcpServerCapabilitiesListResponse> {
        Ok(GatewayMcpServerCapabilitiesListResponse {
            data: self.data,
            counts: self.counts,
            total: self.total,
            has_more: self.has_more,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpServerCapabilitiesListResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpServerCapabilitiesListResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpServerCapabilitiesListResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerCapabilitiesListResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayMcpServerCapabilitiesListResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerCapabilitiesListResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000863`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayMcpServerCapabilityItem {
    #[serde(rename = "name", default)]
    pub name: Optional<String>,
    #[serde(rename = "type", default)]
    pub r#type: Optional<String>,
    #[serde(rename = "title", default)]
    pub title: Patch<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "icons", default)]
    pub icons: Patch<Vec<JsonValue>>,
    #[serde(rename = "enabled", default)]
    pub enabled: Optional<bool>,
    #[serde(rename = "integration_enabled", default)]
    pub integration_enabled: Patch<bool>,
    #[serde(rename = "input_schema", default)]
    pub input_schema: Patch<GatewayMcpServerCapabilityItemInputSchema>,
    #[serde(rename = "output_schema", default)]
    pub output_schema: Patch<GatewayMcpServerCapabilityItemOutputSchema>,
    #[serde(rename = "execution", default)]
    pub execution: Patch<GatewayMcpServerCapabilityItemExecution>,
    #[serde(rename = "annotations", default)]
    pub annotations: Patch<GatewayMcpServerCapabilityItemAnnotations>,
    #[serde(rename = "arguments", default)]
    pub arguments: Patch<Vec<JsonValue>>,
    #[serde(rename = "uri", default)]
    pub uri: Patch<String>,
    #[serde(rename = "uri_template", default)]
    pub uri_template: Patch<String>,
    #[serde(rename = "mime_type", default)]
    pub mime_type: Patch<String>,
    #[serde(rename = "size", default)]
    pub size: Patch<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayMcpServerCapabilityItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "name",
            "type",
            "title",
            "description",
            "icons",
            "enabled",
            "integration_enabled",
            "input_schema",
            "output_schema",
            "execution",
            "annotations",
            "arguments",
            "uri",
            "uri_template",
            "mime_type",
            "size",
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
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        if !self.title.is_unset() {
            map.serialize_entry("title", &self.title)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.icons.is_unset() {
            map.serialize_entry("icons", &self.icons)?;
        }
        if !self.enabled.is_unset() {
            map.serialize_entry("enabled", &self.enabled)?;
        }
        if !self.integration_enabled.is_unset() {
            map.serialize_entry("integration_enabled", &self.integration_enabled)?;
        }
        if !self.input_schema.is_unset() {
            map.serialize_entry("input_schema", &self.input_schema)?;
        }
        if !self.output_schema.is_unset() {
            map.serialize_entry("output_schema", &self.output_schema)?;
        }
        if !self.execution.is_unset() {
            map.serialize_entry("execution", &self.execution)?;
        }
        if !self.annotations.is_unset() {
            map.serialize_entry("annotations", &self.annotations)?;
        }
        if !self.arguments.is_unset() {
            map.serialize_entry("arguments", &self.arguments)?;
        }
        if !self.uri.is_unset() {
            map.serialize_entry("uri", &self.uri)?;
        }
        if !self.uri_template.is_unset() {
            map.serialize_entry("uri_template", &self.uri_template)?;
        }
        if !self.mime_type.is_unset() {
            map.serialize_entry("mime_type", &self.mime_type)?;
        }
        if !self.size.is_unset() {
            map.serialize_entry("size", &self.size)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMcpServerCapabilityItem {
    pub fn builder() -> GatewayMcpServerCapabilityItemBuilder {
        GatewayMcpServerCapabilityItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000863";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpServerCapabilityItemBuilder {
    name: Optional<String>,
    r#type: Optional<String>,
    title: Patch<String>,
    description: Patch<String>,
    icons: Patch<Vec<JsonValue>>,
    enabled: Optional<bool>,
    integration_enabled: Patch<bool>,
    input_schema: Patch<GatewayMcpServerCapabilityItemInputSchema>,
    output_schema: Patch<GatewayMcpServerCapabilityItemOutputSchema>,
    execution: Patch<GatewayMcpServerCapabilityItemExecution>,
    annotations: Patch<GatewayMcpServerCapabilityItemAnnotations>,
    arguments: Patch<Vec<JsonValue>>,
    uri: Patch<String>,
    uri_template: Patch<String>,
    mime_type: Patch<String>,
    size: Patch<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpServerCapabilityItemBuilder {
    pub fn name(mut self, value: Optional<String>) -> Self {
        self.name = value;
        self
    }
    pub fn r#type(mut self, value: Optional<String>) -> Self {
        self.r#type = value;
        self
    }
    pub fn title(mut self, value: Patch<String>) -> Self {
        self.title = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn icons(mut self, value: Patch<Vec<JsonValue>>) -> Self {
        self.icons = value;
        self
    }
    pub fn enabled(mut self, value: Optional<bool>) -> Self {
        self.enabled = value;
        self
    }
    pub fn integration_enabled(mut self, value: Patch<bool>) -> Self {
        self.integration_enabled = value;
        self
    }
    pub fn input_schema(mut self, value: Patch<GatewayMcpServerCapabilityItemInputSchema>) -> Self {
        self.input_schema = value;
        self
    }
    pub fn output_schema(
        mut self,
        value: Patch<GatewayMcpServerCapabilityItemOutputSchema>,
    ) -> Self {
        self.output_schema = value;
        self
    }
    pub fn execution(mut self, value: Patch<GatewayMcpServerCapabilityItemExecution>) -> Self {
        self.execution = value;
        self
    }
    pub fn annotations(mut self, value: Patch<GatewayMcpServerCapabilityItemAnnotations>) -> Self {
        self.annotations = value;
        self
    }
    pub fn arguments(mut self, value: Patch<Vec<JsonValue>>) -> Self {
        self.arguments = value;
        self
    }
    pub fn uri(mut self, value: Patch<String>) -> Self {
        self.uri = value;
        self
    }
    pub fn uri_template(mut self, value: Patch<String>) -> Self {
        self.uri_template = value;
        self
    }
    pub fn mime_type(mut self, value: Patch<String>) -> Self {
        self.mime_type = value;
        self
    }
    pub fn size(mut self, value: Patch<FiniteNumber>) -> Self {
        self.size = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayMcpServerCapabilityItem> {
        Ok(GatewayMcpServerCapabilityItem {
            name: self.name,
            r#type: self.r#type,
            title: self.title,
            description: self.description,
            icons: self.icons,
            enabled: self.enabled,
            integration_enabled: self.integration_enabled,
            input_schema: self.input_schema,
            output_schema: self.output_schema,
            execution: self.execution,
            annotations: self.annotations,
            arguments: self.arguments,
            uri: self.uri,
            uri_template: self.uri_template,
            mime_type: self.mime_type,
            size: self.size,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpServerCapabilityItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpServerCapabilityItem::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpServerCapabilityItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerCapabilityItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayMcpServerCapabilityItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerCapabilityItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000898`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayMcpServerCapabilityItemAnnotations {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayMcpServerCapabilityItemAnnotations {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMcpServerCapabilityItemAnnotations {
    pub fn builder() -> GatewayMcpServerCapabilityItemAnnotationsBuilder {
        GatewayMcpServerCapabilityItemAnnotationsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000898";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpServerCapabilityItemAnnotationsBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpServerCapabilityItemAnnotationsBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayMcpServerCapabilityItemAnnotations> {
        Ok(GatewayMcpServerCapabilityItemAnnotations {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpServerCapabilityItemAnnotations> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpServerCapabilityItemAnnotations::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpServerCapabilityItemAnnotationsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerCapabilityItemAnnotationsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayMcpServerCapabilityItemAnnotations {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerCapabilityItemAnnotations([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000894`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayMcpServerCapabilityItemExecution {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayMcpServerCapabilityItemExecution {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMcpServerCapabilityItemExecution {
    pub fn builder() -> GatewayMcpServerCapabilityItemExecutionBuilder {
        GatewayMcpServerCapabilityItemExecutionBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000894";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpServerCapabilityItemExecutionBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpServerCapabilityItemExecutionBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayMcpServerCapabilityItemExecution> {
        Ok(GatewayMcpServerCapabilityItemExecution {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpServerCapabilityItemExecution> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpServerCapabilityItemExecution::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpServerCapabilityItemExecutionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerCapabilityItemExecutionBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayMcpServerCapabilityItemExecution {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerCapabilityItemExecution([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000886`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayMcpServerCapabilityItemInputSchema {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayMcpServerCapabilityItemInputSchema {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMcpServerCapabilityItemInputSchema {
    pub fn builder() -> GatewayMcpServerCapabilityItemInputSchemaBuilder {
        GatewayMcpServerCapabilityItemInputSchemaBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000886";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpServerCapabilityItemInputSchemaBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpServerCapabilityItemInputSchemaBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayMcpServerCapabilityItemInputSchema> {
        Ok(GatewayMcpServerCapabilityItemInputSchema {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpServerCapabilityItemInputSchema> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpServerCapabilityItemInputSchema::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpServerCapabilityItemInputSchemaBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerCapabilityItemInputSchemaBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayMcpServerCapabilityItemInputSchema {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerCapabilityItemInputSchema([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000890`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayMcpServerCapabilityItemOutputSchema {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayMcpServerCapabilityItemOutputSchema {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMcpServerCapabilityItemOutputSchema {
    pub fn builder() -> GatewayMcpServerCapabilityItemOutputSchemaBuilder {
        GatewayMcpServerCapabilityItemOutputSchemaBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000890";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpServerCapabilityItemOutputSchemaBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpServerCapabilityItemOutputSchemaBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayMcpServerCapabilityItemOutputSchema> {
        Ok(GatewayMcpServerCapabilityItemOutputSchema {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpServerCapabilityItemOutputSchema> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpServerCapabilityItemOutputSchema::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpServerCapabilityItemOutputSchemaBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerCapabilityItemOutputSchemaBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayMcpServerCapabilityItemOutputSchema {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerCapabilityItemOutputSchema([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001049`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayMcpServerConnectionDeleteResponse {
    #[serde(rename = "success", default)]
    pub success: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayMcpServerConnectionDeleteResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["success"];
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
        if !self.success.is_unset() {
            map.serialize_entry("success", &self.success)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMcpServerConnectionDeleteResponse {
    pub fn builder() -> GatewayMcpServerConnectionDeleteResponseBuilder {
        GatewayMcpServerConnectionDeleteResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001049";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpServerConnectionDeleteResponseBuilder {
    success: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpServerConnectionDeleteResponseBuilder {
    pub fn success(mut self, value: Optional<bool>) -> Self {
        self.success = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayMcpServerConnectionDeleteResponse> {
        Ok(GatewayMcpServerConnectionDeleteResponse {
            success: self.success,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpServerConnectionDeleteResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpServerConnectionDeleteResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpServerConnectionDeleteResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerConnectionDeleteResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayMcpServerConnectionDeleteResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerConnectionDeleteResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001025`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayMcpServerConnectionItem {
    #[serde(rename = "user_id", default)]
    pub user_id: Optional<String>,
    #[serde(rename = "connected", default)]
    pub connected: Optional<bool>,
    #[serde(rename = "created_at", default)]
    pub created_at: Optional<String>,
    #[serde(rename = "last_updated_at", default)]
    pub last_updated_at: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayMcpServerConnectionItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["user_id", "connected", "created_at", "last_updated_at"];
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
        if !self.user_id.is_unset() {
            map.serialize_entry("user_id", &self.user_id)?;
        }
        if !self.connected.is_unset() {
            map.serialize_entry("connected", &self.connected)?;
        }
        if !self.created_at.is_unset() {
            map.serialize_entry("created_at", &self.created_at)?;
        }
        if !self.last_updated_at.is_unset() {
            map.serialize_entry("last_updated_at", &self.last_updated_at)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMcpServerConnectionItem {
    pub fn builder() -> GatewayMcpServerConnectionItemBuilder {
        GatewayMcpServerConnectionItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001025";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpServerConnectionItemBuilder {
    user_id: Optional<String>,
    connected: Optional<bool>,
    created_at: Optional<String>,
    last_updated_at: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpServerConnectionItemBuilder {
    pub fn user_id(mut self, value: Optional<String>) -> Self {
        self.user_id = value;
        self
    }
    pub fn connected(mut self, value: Optional<bool>) -> Self {
        self.connected = value;
        self
    }
    pub fn created_at(mut self, value: Optional<String>) -> Self {
        self.created_at = value;
        self
    }
    pub fn last_updated_at(mut self, value: Optional<String>) -> Self {
        self.last_updated_at = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayMcpServerConnectionItem> {
        Ok(GatewayMcpServerConnectionItem {
            user_id: self.user_id,
            connected: self.connected,
            created_at: self.created_at,
            last_updated_at: self.last_updated_at,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpServerConnectionItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpServerConnectionItem::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpServerConnectionItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerConnectionItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayMcpServerConnectionItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerConnectionItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001035`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayMcpServerConnectionsListResponse {
    #[serde(rename = "data", default)]
    pub data: Optional<Vec<GatewayMcpServerConnectionItem>>,
    #[serde(rename = "total", default)]
    pub total: Optional<FiniteNumber>,
    #[serde(rename = "has_more", default)]
    pub has_more: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayMcpServerConnectionsListResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["data", "total", "has_more"];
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
        if !self.total.is_unset() {
            map.serialize_entry("total", &self.total)?;
        }
        if !self.has_more.is_unset() {
            map.serialize_entry("has_more", &self.has_more)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMcpServerConnectionsListResponse {
    pub fn builder() -> GatewayMcpServerConnectionsListResponseBuilder {
        GatewayMcpServerConnectionsListResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001035";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpServerConnectionsListResponseBuilder {
    data: Optional<Vec<GatewayMcpServerConnectionItem>>,
    total: Optional<FiniteNumber>,
    has_more: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpServerConnectionsListResponseBuilder {
    pub fn data(mut self, value: Optional<Vec<GatewayMcpServerConnectionItem>>) -> Self {
        self.data = value;
        self
    }
    pub fn total(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total = value;
        self
    }
    pub fn has_more(mut self, value: Optional<bool>) -> Self {
        self.has_more = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayMcpServerConnectionsListResponse> {
        Ok(GatewayMcpServerConnectionsListResponse {
            data: self.data,
            total: self.total,
            has_more: self.has_more,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpServerConnectionsListResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpServerConnectionsListResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpServerConnectionsListResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerConnectionsListResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayMcpServerConnectionsListResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerConnectionsListResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000780`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayMcpServerCreateResponse {
    #[serde(rename = "id", default)]
    pub id: Optional<String>,
    #[serde(rename = "slug", default)]
    pub slug: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayMcpServerCreateResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "slug"];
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
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        if !self.slug.is_unset() {
            map.serialize_entry("slug", &self.slug)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMcpServerCreateResponse {
    pub fn builder() -> GatewayMcpServerCreateResponseBuilder {
        GatewayMcpServerCreateResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000780";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpServerCreateResponseBuilder {
    id: Optional<String>,
    slug: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpServerCreateResponseBuilder {
    pub fn id(mut self, value: Optional<String>) -> Self {
        self.id = value;
        self
    }
    pub fn slug(mut self, value: Optional<String>) -> Self {
        self.slug = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayMcpServerCreateResponse> {
        Ok(GatewayMcpServerCreateResponse {
            id: self.id,
            slug: self.slug,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpServerCreateResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpServerCreateResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpServerCreateResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerCreateResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayMcpServerCreateResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerCreateResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000723`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct GatewayMcpServerListItem {
    pub id: Optional<String>,
    pub organisation_id: Optional<String>,
    pub name: Optional<String>,
    pub description: Patch<String>,
    pub status: Optional<String>,
    pub created_at: Optional<String>,
    pub owner_id: Optional<String>,
    pub slug: Optional<String>,
    pub workspace_id: Patch<String>,
    pub mcp_integration_id: Optional<String>,
    pub mcp_integration_slug: Patch<String>,
    pub mcp_integration_url: Patch<String>,
    pub auth_type: Optional<String>,
    pub workspace_name: Patch<String>,
    pub workspace_slug: Patch<String>,
    pub url: Optional<String>,
    pub tags: Patch<TypedMap<String>>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for GatewayMcpServerListItem {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut tags: Patch<TypedMap<String>> = Default::default();
        if let Some(value) = raw.remove("tags") {
            match crate::json_decode::from_value::<Patch<TypedMap<String>>>(value.clone()) {
                Ok(value) => tags = value,
                Err(_) => {
                    raw.insert("tags".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "id", default)]
            id: Optional<String>,
            #[serde(rename = "organisation_id", default)]
            organisation_id: Optional<String>,
            #[serde(rename = "name", default)]
            name: Optional<String>,
            #[serde(rename = "description", default)]
            description: Patch<String>,
            #[serde(rename = "status", default)]
            status: Optional<String>,
            #[serde(rename = "created_at", default)]
            created_at: Optional<String>,
            #[serde(rename = "owner_id", default)]
            owner_id: Optional<String>,
            #[serde(rename = "slug", default)]
            slug: Optional<String>,
            #[serde(rename = "workspace_id", default)]
            workspace_id: Patch<String>,
            #[serde(rename = "mcp_integration_id", default)]
            mcp_integration_id: Optional<String>,
            #[serde(rename = "mcp_integration_slug", default)]
            mcp_integration_slug: Patch<String>,
            #[serde(rename = "mcp_integration_url", default)]
            mcp_integration_url: Patch<String>,
            #[serde(rename = "auth_type", default)]
            auth_type: Optional<String>,
            #[serde(rename = "workspace_name", default)]
            workspace_name: Patch<String>,
            #[serde(rename = "workspace_slug", default)]
            workspace_slug: Patch<String>,
            #[serde(rename = "url", default)]
            url: Optional<String>,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            id: baseline.id,
            organisation_id: baseline.organisation_id,
            name: baseline.name,
            description: baseline.description,
            status: baseline.status,
            created_at: baseline.created_at,
            owner_id: baseline.owner_id,
            slug: baseline.slug,
            workspace_id: baseline.workspace_id,
            mcp_integration_id: baseline.mcp_integration_id,
            mcp_integration_slug: baseline.mcp_integration_slug,
            mcp_integration_url: baseline.mcp_integration_url,
            auth_type: baseline.auth_type,
            workspace_name: baseline.workspace_name,
            workspace_slug: baseline.workspace_slug,
            url: baseline.url,
            tags,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for GatewayMcpServerListItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "organisation_id",
            "name",
            "description",
            "status",
            "created_at",
            "owner_id",
            "slug",
            "workspace_id",
            "mcp_integration_id",
            "mcp_integration_slug",
            "mcp_integration_url",
            "auth_type",
            "workspace_name",
            "workspace_slug",
            "url",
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
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        if !self.organisation_id.is_unset() {
            map.serialize_entry("organisation_id", &self.organisation_id)?;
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
        if !self.created_at.is_unset() {
            map.serialize_entry("created_at", &self.created_at)?;
        }
        if !self.owner_id.is_unset() {
            map.serialize_entry("owner_id", &self.owner_id)?;
        }
        if !self.slug.is_unset() {
            map.serialize_entry("slug", &self.slug)?;
        }
        if !self.workspace_id.is_unset() {
            map.serialize_entry("workspace_id", &self.workspace_id)?;
        }
        if !self.mcp_integration_id.is_unset() {
            map.serialize_entry("mcp_integration_id", &self.mcp_integration_id)?;
        }
        if !self.mcp_integration_slug.is_unset() {
            map.serialize_entry("mcp_integration_slug", &self.mcp_integration_slug)?;
        }
        if !self.mcp_integration_url.is_unset() {
            map.serialize_entry("mcp_integration_url", &self.mcp_integration_url)?;
        }
        if !self.auth_type.is_unset() {
            map.serialize_entry("auth_type", &self.auth_type)?;
        }
        if !self.workspace_name.is_unset() {
            map.serialize_entry("workspace_name", &self.workspace_name)?;
        }
        if !self.workspace_slug.is_unset() {
            map.serialize_entry("workspace_slug", &self.workspace_slug)?;
        }
        if !self.url.is_unset() {
            map.serialize_entry("url", &self.url)?;
        }
        if !self.tags.is_unset() {
            map.serialize_entry("tags", &self.tags)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "tags" && !self.tags.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMcpServerListItem {
    pub fn builder() -> GatewayMcpServerListItemBuilder {
        GatewayMcpServerListItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000723";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpServerListItemBuilder {
    id: Optional<String>,
    organisation_id: Optional<String>,
    name: Optional<String>,
    description: Patch<String>,
    status: Optional<String>,
    created_at: Optional<String>,
    owner_id: Optional<String>,
    slug: Optional<String>,
    workspace_id: Patch<String>,
    mcp_integration_id: Optional<String>,
    mcp_integration_slug: Patch<String>,
    mcp_integration_url: Patch<String>,
    auth_type: Optional<String>,
    workspace_name: Patch<String>,
    workspace_slug: Patch<String>,
    url: Optional<String>,
    tags: Patch<TypedMap<String>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpServerListItemBuilder {
    pub fn id(mut self, value: Optional<String>) -> Self {
        self.id = value;
        self
    }
    pub fn organisation_id(mut self, value: Optional<String>) -> Self {
        self.organisation_id = value;
        self
    }
    pub fn name(mut self, value: Optional<String>) -> Self {
        self.name = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn status(mut self, value: Optional<String>) -> Self {
        self.status = value;
        self
    }
    pub fn created_at(mut self, value: Optional<String>) -> Self {
        self.created_at = value;
        self
    }
    pub fn owner_id(mut self, value: Optional<String>) -> Self {
        self.owner_id = value;
        self
    }
    pub fn slug(mut self, value: Optional<String>) -> Self {
        self.slug = value;
        self
    }
    pub fn workspace_id(mut self, value: Patch<String>) -> Self {
        self.workspace_id = value;
        self
    }
    pub fn mcp_integration_id(mut self, value: Optional<String>) -> Self {
        self.mcp_integration_id = value;
        self
    }
    pub fn mcp_integration_slug(mut self, value: Patch<String>) -> Self {
        self.mcp_integration_slug = value;
        self
    }
    pub fn mcp_integration_url(mut self, value: Patch<String>) -> Self {
        self.mcp_integration_url = value;
        self
    }
    pub fn auth_type(mut self, value: Optional<String>) -> Self {
        self.auth_type = value;
        self
    }
    pub fn workspace_name(mut self, value: Patch<String>) -> Self {
        self.workspace_name = value;
        self
    }
    pub fn workspace_slug(mut self, value: Patch<String>) -> Self {
        self.workspace_slug = value;
        self
    }
    pub fn url(mut self, value: Optional<String>) -> Self {
        self.url = value;
        self
    }
    pub fn tags(mut self, value: Patch<TypedMap<String>>) -> Self {
        self.tags = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayMcpServerListItem> {
        Ok(GatewayMcpServerListItem {
            id: self.id,
            organisation_id: self.organisation_id,
            name: self.name,
            description: self.description,
            status: self.status,
            created_at: self.created_at,
            owner_id: self.owner_id,
            slug: self.slug,
            workspace_id: self.workspace_id,
            mcp_integration_id: self.mcp_integration_id,
            mcp_integration_slug: self.mcp_integration_slug,
            mcp_integration_url: self.mcp_integration_url,
            auth_type: self.auth_type,
            workspace_name: self.workspace_name,
            workspace_slug: self.workspace_slug,
            url: self.url,
            tags: self.tags,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpServerListItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpServerListItem::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpServerListItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerListItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayMcpServerListItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerListItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000763`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayMcpServerListResponse {
    #[serde(rename = "data", default)]
    pub data: Optional<Vec<GatewayMcpServerListItem>>,
    #[serde(rename = "total", default)]
    pub total: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayMcpServerListResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["data", "total"];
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
        if !self.total.is_unset() {
            map.serialize_entry("total", &self.total)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMcpServerListResponse {
    pub fn builder() -> GatewayMcpServerListResponseBuilder {
        GatewayMcpServerListResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000763";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpServerListResponseBuilder {
    data: Optional<Vec<GatewayMcpServerListItem>>,
    total: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpServerListResponseBuilder {
    pub fn data(mut self, value: Optional<Vec<GatewayMcpServerListItem>>) -> Self {
        self.data = value;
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
    pub fn build(self) -> crate::Result<GatewayMcpServerListResponse> {
        Ok(GatewayMcpServerListResponse {
            data: self.data,
            total: self.total,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpServerListResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpServerListResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpServerListResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerListResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayMcpServerListResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerListResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000544`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayMcpServerMapping {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "guardrail_id")]
    pub guardrail_id: String,
    #[serde(rename = "mcp_server_id")]
    pub mcp_server_id: String,
    #[serde(rename = "run_on")]
    pub run_on: Vec<String>,
    #[serde(rename = "capability_ids", default)]
    pub capability_ids: Optional<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayMcpServerMapping {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "guardrail_id",
            "mcp_server_id",
            "run_on",
            "capability_ids",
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
        map.serialize_entry("guardrail_id", &self.guardrail_id)?;
        map.serialize_entry("mcp_server_id", &self.mcp_server_id)?;
        map.serialize_entry("run_on", &self.run_on)?;
        if !self.capability_ids.is_unset() {
            map.serialize_entry("capability_ids", &self.capability_ids)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMcpServerMapping {
    pub fn builder() -> GatewayMcpServerMappingBuilder {
        GatewayMcpServerMappingBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000544";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpServerMappingBuilder {
    id: Option<String>,
    guardrail_id: Option<String>,
    mcp_server_id: Option<String>,
    run_on: Option<Vec<String>>,
    capability_ids: Optional<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpServerMappingBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn guardrail_id(mut self, value: String) -> Self {
        self.guardrail_id = Some(value);
        self
    }
    pub fn mcp_server_id(mut self, value: String) -> Self {
        self.mcp_server_id = Some(value);
        self
    }
    pub fn run_on(mut self, value: Vec<String>) -> Self {
        self.run_on = Some(value);
        self
    }
    pub fn capability_ids(mut self, value: Optional<Vec<String>>) -> Self {
        self.capability_ids = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayMcpServerMapping> {
        Ok(GatewayMcpServerMapping {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            guardrail_id: self
                .guardrail_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            mcp_server_id: self
                .mcp_server_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            run_on: self
                .run_on
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            capability_ids: self.capability_ids,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpServerMapping> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpServerMapping::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpServerMappingBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerMappingBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayMcpServerMapping {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerMapping([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002082`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayMcpServerMappingsResponse {
    Variant1(Vec<GatewayMcpServerMapping>),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayMcpServerMappingsResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerMappingsResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000805`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayMcpServerMcpIntegrationDetails {
    #[serde(rename = "id", default)]
    pub id: Optional<String>,
    #[serde(rename = "slug", default)]
    pub slug: Optional<String>,
    #[serde(rename = "status", default)]
    pub status: Optional<String>,
    #[serde(rename = "configurations", default)]
    pub configurations: Patch<GatewayMcpServerMcpIntegrationDetailsConfigurations>,
    #[serde(rename = "url", default)]
    pub url: Optional<String>,
    #[serde(rename = "transport", default)]
    pub transport: Optional<String>,
    #[serde(rename = "auth_type", default)]
    pub auth_type: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayMcpServerMcpIntegrationDetails {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "slug",
            "status",
            "configurations",
            "url",
            "transport",
            "auth_type",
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
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        if !self.slug.is_unset() {
            map.serialize_entry("slug", &self.slug)?;
        }
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        if !self.configurations.is_unset() {
            map.serialize_entry("configurations", &self.configurations)?;
        }
        if !self.url.is_unset() {
            map.serialize_entry("url", &self.url)?;
        }
        if !self.transport.is_unset() {
            map.serialize_entry("transport", &self.transport)?;
        }
        if !self.auth_type.is_unset() {
            map.serialize_entry("auth_type", &self.auth_type)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMcpServerMcpIntegrationDetails {
    pub fn builder() -> GatewayMcpServerMcpIntegrationDetailsBuilder {
        GatewayMcpServerMcpIntegrationDetailsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000805";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpServerMcpIntegrationDetailsBuilder {
    id: Optional<String>,
    slug: Optional<String>,
    status: Optional<String>,
    configurations: Patch<GatewayMcpServerMcpIntegrationDetailsConfigurations>,
    url: Optional<String>,
    transport: Optional<String>,
    auth_type: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpServerMcpIntegrationDetailsBuilder {
    pub fn id(mut self, value: Optional<String>) -> Self {
        self.id = value;
        self
    }
    pub fn slug(mut self, value: Optional<String>) -> Self {
        self.slug = value;
        self
    }
    pub fn status(mut self, value: Optional<String>) -> Self {
        self.status = value;
        self
    }
    pub fn configurations(
        mut self,
        value: Patch<GatewayMcpServerMcpIntegrationDetailsConfigurations>,
    ) -> Self {
        self.configurations = value;
        self
    }
    pub fn url(mut self, value: Optional<String>) -> Self {
        self.url = value;
        self
    }
    pub fn transport(mut self, value: Optional<String>) -> Self {
        self.transport = value;
        self
    }
    pub fn auth_type(mut self, value: Optional<String>) -> Self {
        self.auth_type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayMcpServerMcpIntegrationDetails> {
        Ok(GatewayMcpServerMcpIntegrationDetails {
            id: self.id,
            slug: self.slug,
            status: self.status,
            configurations: self.configurations,
            url: self.url,
            transport: self.transport,
            auth_type: self.auth_type,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpServerMcpIntegrationDetails> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpServerMcpIntegrationDetails::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpServerMcpIntegrationDetailsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerMcpIntegrationDetailsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayMcpServerMcpIntegrationDetails {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerMcpIntegrationDetails([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000815`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayMcpServerMcpIntegrationDetailsConfigurations {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayMcpServerMcpIntegrationDetailsConfigurations {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMcpServerMcpIntegrationDetailsConfigurations {
    pub fn builder() -> GatewayMcpServerMcpIntegrationDetailsConfigurationsBuilder {
        GatewayMcpServerMcpIntegrationDetailsConfigurationsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000815";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpServerMcpIntegrationDetailsConfigurationsBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpServerMcpIntegrationDetailsConfigurationsBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayMcpServerMcpIntegrationDetailsConfigurations> {
        Ok(GatewayMcpServerMcpIntegrationDetailsConfigurations {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpServerMcpIntegrationDetailsConfigurations> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpServerMcpIntegrationDetailsConfigurations::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpServerMcpIntegrationDetailsConfigurationsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerMcpIntegrationDetailsConfigurationsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayMcpServerMcpIntegrationDetailsConfigurations {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerMcpIntegrationDetailsConfigurations([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000975`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayMcpServerUserAccessItem {
    #[serde(rename = "user_id", default)]
    pub user_id: Optional<String>,
    #[serde(rename = "first_name", default)]
    pub first_name: Patch<String>,
    #[serde(rename = "last_name", default)]
    pub last_name: Patch<String>,
    #[serde(rename = "enabled", default)]
    pub enabled: Optional<bool>,
    #[serde(rename = "has_override", default)]
    pub has_override: Optional<bool>,
    #[serde(rename = "connection_status", default)]
    pub connection_status: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayMcpServerUserAccessItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "user_id",
            "first_name",
            "last_name",
            "enabled",
            "has_override",
            "connection_status",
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
        if !self.user_id.is_unset() {
            map.serialize_entry("user_id", &self.user_id)?;
        }
        if !self.first_name.is_unset() {
            map.serialize_entry("first_name", &self.first_name)?;
        }
        if !self.last_name.is_unset() {
            map.serialize_entry("last_name", &self.last_name)?;
        }
        if !self.enabled.is_unset() {
            map.serialize_entry("enabled", &self.enabled)?;
        }
        if !self.has_override.is_unset() {
            map.serialize_entry("has_override", &self.has_override)?;
        }
        if !self.connection_status.is_unset() {
            map.serialize_entry("connection_status", &self.connection_status)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMcpServerUserAccessItem {
    pub fn builder() -> GatewayMcpServerUserAccessItemBuilder {
        GatewayMcpServerUserAccessItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000975";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpServerUserAccessItemBuilder {
    user_id: Optional<String>,
    first_name: Patch<String>,
    last_name: Patch<String>,
    enabled: Optional<bool>,
    has_override: Optional<bool>,
    connection_status: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpServerUserAccessItemBuilder {
    pub fn user_id(mut self, value: Optional<String>) -> Self {
        self.user_id = value;
        self
    }
    pub fn first_name(mut self, value: Patch<String>) -> Self {
        self.first_name = value;
        self
    }
    pub fn last_name(mut self, value: Patch<String>) -> Self {
        self.last_name = value;
        self
    }
    pub fn enabled(mut self, value: Optional<bool>) -> Self {
        self.enabled = value;
        self
    }
    pub fn has_override(mut self, value: Optional<bool>) -> Self {
        self.has_override = value;
        self
    }
    pub fn connection_status(mut self, value: Optional<String>) -> Self {
        self.connection_status = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayMcpServerUserAccessItem> {
        Ok(GatewayMcpServerUserAccessItem {
            user_id: self.user_id,
            first_name: self.first_name,
            last_name: self.last_name,
            enabled: self.enabled,
            has_override: self.has_override,
            connection_status: self.connection_status,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpServerUserAccessItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpServerUserAccessItem::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpServerUserAccessItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerUserAccessItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayMcpServerUserAccessItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServerUserAccessItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000769`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct GatewayMcpServersClientCreateRequest {
    pub workspace_id: Optional<String>,
    pub name: String,
    pub description: Patch<String>,
    pub mcp_integration_id: String,
    pub slug: Optional<String>,
    pub tags: Patch<TypedMap<String>>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for GatewayMcpServersClientCreateRequest {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut tags: Patch<TypedMap<String>> = Default::default();
        if let Some(value) = raw.remove("tags") {
            match crate::json_decode::from_value::<Patch<TypedMap<String>>>(value.clone()) {
                Ok(value) => tags = value,
                Err(_) => {
                    raw.insert("tags".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "workspace_id", default)]
            workspace_id: Optional<String>,
            #[serde(rename = "name")]
            name: String,
            #[serde(rename = "description", default)]
            description: Patch<String>,
            #[serde(rename = "mcp_integration_id")]
            mcp_integration_id: String,
            #[serde(rename = "slug", default)]
            slug: Optional<String>,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            workspace_id: baseline.workspace_id,
            name: baseline.name,
            description: baseline.description,
            mcp_integration_id: baseline.mcp_integration_id,
            slug: baseline.slug,
            tags,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for GatewayMcpServersClientCreateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "workspace_id",
            "name",
            "description",
            "mcp_integration_id",
            "slug",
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
        if !self.workspace_id.is_unset() {
            map.serialize_entry("workspace_id", &self.workspace_id)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        map.serialize_entry("mcp_integration_id", &self.mcp_integration_id)?;
        if !self.slug.is_unset() {
            map.serialize_entry("slug", &self.slug)?;
        }
        if !self.tags.is_unset() {
            map.serialize_entry("tags", &self.tags)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "tags" && !self.tags.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMcpServersClientCreateRequest {
    pub fn builder() -> GatewayMcpServersClientCreateRequestBuilder {
        GatewayMcpServersClientCreateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pk8e5_s000769";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpServersClientCreateRequestBuilder {
    workspace_id: Optional<String>,
    name: Option<String>,
    description: Patch<String>,
    mcp_integration_id: Option<String>,
    slug: Optional<String>,
    tags: Patch<TypedMap<String>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpServersClientCreateRequestBuilder {
    pub fn workspace_id(mut self, value: Optional<String>) -> Self {
        self.workspace_id = value;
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
    pub fn mcp_integration_id(mut self, value: String) -> Self {
        self.mcp_integration_id = Some(value);
        self
    }
    pub fn slug(mut self, value: Optional<String>) -> Self {
        self.slug = value;
        self
    }
    pub fn tags(mut self, value: Patch<TypedMap<String>>) -> Self {
        self.tags = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayMcpServersClientCreateRequest> {
        Ok(GatewayMcpServersClientCreateRequest {
            workspace_id: self.workspace_id,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            mcp_integration_id: self
                .mcp_integration_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            slug: self.slug,
            tags: self.tags,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpServersClientCreateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpServersClientCreateRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpServersClientCreateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServersClientCreateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayMcpServersClientCreateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServersClientCreateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001043`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayMcpServersClientDeleteConnectionsOptions {
    #[serde(rename = "user_id", default)]
    pub user_id: Optional<String>,
    #[serde(rename = "workspace_id", default)]
    pub workspace_id: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayMcpServersClientDeleteConnectionsOptions {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["user_id", "workspace_id"];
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
        if !self.user_id.is_unset() {
            map.serialize_entry("user_id", &self.user_id)?;
        }
        if !self.workspace_id.is_unset() {
            map.serialize_entry("workspace_id", &self.workspace_id)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMcpServersClientDeleteConnectionsOptions {
    pub fn builder() -> GatewayMcpServersClientDeleteConnectionsOptionsBuilder {
        GatewayMcpServersClientDeleteConnectionsOptionsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001043";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpServersClientDeleteConnectionsOptionsBuilder {
    user_id: Optional<String>,
    workspace_id: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpServersClientDeleteConnectionsOptionsBuilder {
    pub fn user_id(mut self, value: Optional<String>) -> Self {
        self.user_id = value;
        self
    }
    pub fn workspace_id(mut self, value: Optional<String>) -> Self {
        self.workspace_id = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayMcpServersClientDeleteConnectionsOptions> {
        Ok(GatewayMcpServersClientDeleteConnectionsOptions {
            user_id: self.user_id,
            workspace_id: self.workspace_id,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpServersClientDeleteConnectionsOptions> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpServersClientDeleteConnectionsOptions::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpServersClientDeleteConnectionsOptionsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServersClientDeleteConnectionsOptionsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayMcpServersClientDeleteConnectionsOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServersClientDeleteConnectionsOptions([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000835`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayMcpServersClientDeleteResponse {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayMcpServersClientDeleteResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMcpServersClientDeleteResponse {
    pub fn builder() -> GatewayMcpServersClientDeleteResponseBuilder {
        GatewayMcpServersClientDeleteResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000835";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpServersClientDeleteResponseBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpServersClientDeleteResponseBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayMcpServersClientDeleteResponse> {
        Ok(GatewayMcpServersClientDeleteResponse {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpServersClientDeleteResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpServersClientDeleteResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpServersClientDeleteResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServersClientDeleteResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayMcpServersClientDeleteResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServersClientDeleteResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000855`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayMcpServersClientGetCapabilitiesOptions {
    #[serde(rename = "page", default)]
    pub page: Optional<FiniteNumber>,
    #[serde(rename = "page_size", default)]
    pub page_size: Optional<FiniteNumber>,
    #[serde(rename = "type", default)]
    pub r#type: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayMcpServersClientGetCapabilitiesOptions {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["page", "page_size", "type"];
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
        if !self.page.is_unset() {
            map.serialize_entry("page", &self.page)?;
        }
        if !self.page_size.is_unset() {
            map.serialize_entry("page_size", &self.page_size)?;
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
impl GatewayMcpServersClientGetCapabilitiesOptions {
    pub fn builder() -> GatewayMcpServersClientGetCapabilitiesOptionsBuilder {
        GatewayMcpServersClientGetCapabilitiesOptionsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000855";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpServersClientGetCapabilitiesOptionsBuilder {
    page: Optional<FiniteNumber>,
    page_size: Optional<FiniteNumber>,
    r#type: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpServersClientGetCapabilitiesOptionsBuilder {
    pub fn page(mut self, value: Optional<FiniteNumber>) -> Self {
        self.page = value;
        self
    }
    pub fn page_size(mut self, value: Optional<FiniteNumber>) -> Self {
        self.page_size = value;
        self
    }
    pub fn r#type(mut self, value: Optional<String>) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayMcpServersClientGetCapabilitiesOptions> {
        Ok(GatewayMcpServersClientGetCapabilitiesOptions {
            page: self.page,
            page_size: self.page_size,
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpServersClientGetCapabilitiesOptions> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpServersClientGetCapabilitiesOptions::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpServersClientGetCapabilitiesOptionsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServersClientGetCapabilitiesOptionsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayMcpServersClientGetCapabilitiesOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServersClientGetCapabilitiesOptions([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001015`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayMcpServersClientGetConnectionsOptions {
    #[serde(rename = "user_id", default)]
    pub user_id: Optional<String>,
    #[serde(rename = "workspace_id", default)]
    pub workspace_id: Optional<String>,
    #[serde(rename = "current_page", default)]
    pub current_page: Optional<FiniteNumber>,
    #[serde(rename = "page_size", default)]
    pub page_size: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayMcpServersClientGetConnectionsOptions {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["user_id", "workspace_id", "current_page", "page_size"];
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
        if !self.user_id.is_unset() {
            map.serialize_entry("user_id", &self.user_id)?;
        }
        if !self.workspace_id.is_unset() {
            map.serialize_entry("workspace_id", &self.workspace_id)?;
        }
        if !self.current_page.is_unset() {
            map.serialize_entry("current_page", &self.current_page)?;
        }
        if !self.page_size.is_unset() {
            map.serialize_entry("page_size", &self.page_size)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMcpServersClientGetConnectionsOptions {
    pub fn builder() -> GatewayMcpServersClientGetConnectionsOptionsBuilder {
        GatewayMcpServersClientGetConnectionsOptionsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001015";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpServersClientGetConnectionsOptionsBuilder {
    user_id: Optional<String>,
    workspace_id: Optional<String>,
    current_page: Optional<FiniteNumber>,
    page_size: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpServersClientGetConnectionsOptionsBuilder {
    pub fn user_id(mut self, value: Optional<String>) -> Self {
        self.user_id = value;
        self
    }
    pub fn workspace_id(mut self, value: Optional<String>) -> Self {
        self.workspace_id = value;
        self
    }
    pub fn current_page(mut self, value: Optional<FiniteNumber>) -> Self {
        self.current_page = value;
        self
    }
    pub fn page_size(mut self, value: Optional<FiniteNumber>) -> Self {
        self.page_size = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayMcpServersClientGetConnectionsOptions> {
        Ok(GatewayMcpServersClientGetConnectionsOptions {
            user_id: self.user_id,
            workspace_id: self.workspace_id,
            current_page: self.current_page,
            page_size: self.page_size,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpServersClientGetConnectionsOptions> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpServersClientGetConnectionsOptions::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpServersClientGetConnectionsOptionsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServersClientGetConnectionsOptionsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayMcpServersClientGetConnectionsOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServersClientGetConnectionsOptions([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000967`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayMcpServersClientGetUserAccessOptions {
    #[serde(rename = "page", default)]
    pub page: Optional<FiniteNumber>,
    #[serde(rename = "page_size", default)]
    pub page_size: Optional<FiniteNumber>,
    #[serde(rename = "search", default)]
    pub search: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayMcpServersClientGetUserAccessOptions {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["page", "page_size", "search"];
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
        if !self.page.is_unset() {
            map.serialize_entry("page", &self.page)?;
        }
        if !self.page_size.is_unset() {
            map.serialize_entry("page_size", &self.page_size)?;
        }
        if !self.search.is_unset() {
            map.serialize_entry("search", &self.search)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMcpServersClientGetUserAccessOptions {
    pub fn builder() -> GatewayMcpServersClientGetUserAccessOptionsBuilder {
        GatewayMcpServersClientGetUserAccessOptionsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000967";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpServersClientGetUserAccessOptionsBuilder {
    page: Optional<FiniteNumber>,
    page_size: Optional<FiniteNumber>,
    search: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpServersClientGetUserAccessOptionsBuilder {
    pub fn page(mut self, value: Optional<FiniteNumber>) -> Self {
        self.page = value;
        self
    }
    pub fn page_size(mut self, value: Optional<FiniteNumber>) -> Self {
        self.page_size = value;
        self
    }
    pub fn search(mut self, value: Optional<String>) -> Self {
        self.search = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayMcpServersClientGetUserAccessOptions> {
        Ok(GatewayMcpServersClientGetUserAccessOptions {
            page: self.page,
            page_size: self.page_size,
            search: self.search,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpServersClientGetUserAccessOptions> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpServersClientGetUserAccessOptions::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpServersClientGetUserAccessOptionsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServersClientGetUserAccessOptionsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayMcpServersClientGetUserAccessOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServersClientGetUserAccessOptions([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000991`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayMcpServersClientGetUserAccessResponse {
    #[serde(rename = "data", default)]
    pub data: Optional<Vec<GatewayMcpServerUserAccessItem>>,
    #[serde(rename = "default_user_access", default)]
    pub default_user_access: Optional<String>,
    #[serde(rename = "total", default)]
    pub total: Optional<FiniteNumber>,
    #[serde(rename = "has_more", default)]
    pub has_more: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayMcpServersClientGetUserAccessResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["data", "default_user_access", "total", "has_more"];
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
        if !self.default_user_access.is_unset() {
            map.serialize_entry("default_user_access", &self.default_user_access)?;
        }
        if !self.total.is_unset() {
            map.serialize_entry("total", &self.total)?;
        }
        if !self.has_more.is_unset() {
            map.serialize_entry("has_more", &self.has_more)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMcpServersClientGetUserAccessResponse {
    pub fn builder() -> GatewayMcpServersClientGetUserAccessResponseBuilder {
        GatewayMcpServersClientGetUserAccessResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000991";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpServersClientGetUserAccessResponseBuilder {
    data: Optional<Vec<GatewayMcpServerUserAccessItem>>,
    default_user_access: Optional<String>,
    total: Optional<FiniteNumber>,
    has_more: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpServersClientGetUserAccessResponseBuilder {
    pub fn data(mut self, value: Optional<Vec<GatewayMcpServerUserAccessItem>>) -> Self {
        self.data = value;
        self
    }
    pub fn default_user_access(mut self, value: Optional<String>) -> Self {
        self.default_user_access = value;
        self
    }
    pub fn total(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total = value;
        self
    }
    pub fn has_more(mut self, value: Optional<bool>) -> Self {
        self.has_more = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayMcpServersClientGetUserAccessResponse> {
        Ok(GatewayMcpServersClientGetUserAccessResponse {
            data: self.data,
            default_user_access: self.default_user_access,
            total: self.total,
            has_more: self.has_more,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpServersClientGetUserAccessResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpServersClientGetUserAccessResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpServersClientGetUserAccessResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServersClientGetUserAccessResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayMcpServersClientGetUserAccessResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServersClientGetUserAccessResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000711`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct GatewayMcpServersClientListOptions {
    pub workspace_id: Optional<String>,
    pub current_page: Optional<FiniteNumber>,
    pub page_size: Optional<FiniteNumber>,
    pub id: Optional<String>,
    pub search: Optional<String>,
    pub tags: Optional<String>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for GatewayMcpServersClientListOptions {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut tags: Optional<String> = Default::default();
        if let Some(value) = raw.remove("tags") {
            match crate::json_decode::from_value::<Optional<String>>(value.clone()) {
                Ok(value) => tags = value,
                Err(_) => {
                    raw.insert("tags".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "workspace_id", default)]
            workspace_id: Optional<String>,
            #[serde(rename = "current_page", default)]
            current_page: Optional<FiniteNumber>,
            #[serde(rename = "page_size", default)]
            page_size: Optional<FiniteNumber>,
            #[serde(rename = "id", default)]
            id: Optional<String>,
            #[serde(rename = "search", default)]
            search: Optional<String>,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            workspace_id: baseline.workspace_id,
            current_page: baseline.current_page,
            page_size: baseline.page_size,
            id: baseline.id,
            search: baseline.search,
            tags,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for GatewayMcpServersClientListOptions {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["workspace_id", "current_page", "page_size", "id", "search"];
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
        if !self.workspace_id.is_unset() {
            map.serialize_entry("workspace_id", &self.workspace_id)?;
        }
        if !self.current_page.is_unset() {
            map.serialize_entry("current_page", &self.current_page)?;
        }
        if !self.page_size.is_unset() {
            map.serialize_entry("page_size", &self.page_size)?;
        }
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        if !self.search.is_unset() {
            map.serialize_entry("search", &self.search)?;
        }
        if !self.tags.is_unset() {
            map.serialize_entry("tags", &self.tags)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "tags" && !self.tags.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMcpServersClientListOptions {
    pub fn builder() -> GatewayMcpServersClientListOptionsBuilder {
        GatewayMcpServersClientListOptionsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pk8e5_s000711";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpServersClientListOptionsBuilder {
    workspace_id: Optional<String>,
    current_page: Optional<FiniteNumber>,
    page_size: Optional<FiniteNumber>,
    id: Optional<String>,
    search: Optional<String>,
    tags: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpServersClientListOptionsBuilder {
    pub fn workspace_id(mut self, value: Optional<String>) -> Self {
        self.workspace_id = value;
        self
    }
    pub fn current_page(mut self, value: Optional<FiniteNumber>) -> Self {
        self.current_page = value;
        self
    }
    pub fn page_size(mut self, value: Optional<FiniteNumber>) -> Self {
        self.page_size = value;
        self
    }
    pub fn id(mut self, value: Optional<String>) -> Self {
        self.id = value;
        self
    }
    pub fn search(mut self, value: Optional<String>) -> Self {
        self.search = value;
        self
    }
    pub fn tags(mut self, value: Optional<String>) -> Self {
        self.tags = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayMcpServersClientListOptions> {
        Ok(GatewayMcpServersClientListOptions {
            workspace_id: self.workspace_id,
            current_page: self.current_page,
            page_size: self.page_size,
            id: self.id,
            search: self.search,
            tags: self.tags,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpServersClientListOptions> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpServersClientListOptions::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpServersClientListOptionsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServersClientListOptionsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayMcpServersClientListOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServersClientListOptions([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000837`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayMcpServersClientTestResponse {
    #[serde(rename = "success", default)]
    pub success: Optional<bool>,
    #[serde(rename = "status_code", default)]
    pub status_code: Patch<FiniteNumber>,
    #[serde(rename = "response_time_ms", default)]
    pub response_time_ms: Patch<FiniteNumber>,
    #[serde(rename = "url", default)]
    pub url: Patch<String>,
    #[serde(rename = "server_name", default)]
    pub server_name: Optional<String>,
    #[serde(rename = "error", default)]
    pub error: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayMcpServersClientTestResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "success",
            "status_code",
            "response_time_ms",
            "url",
            "server_name",
            "error",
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
        if !self.success.is_unset() {
            map.serialize_entry("success", &self.success)?;
        }
        if !self.status_code.is_unset() {
            map.serialize_entry("status_code", &self.status_code)?;
        }
        if !self.response_time_ms.is_unset() {
            map.serialize_entry("response_time_ms", &self.response_time_ms)?;
        }
        if !self.url.is_unset() {
            map.serialize_entry("url", &self.url)?;
        }
        if !self.server_name.is_unset() {
            map.serialize_entry("server_name", &self.server_name)?;
        }
        if !self.error.is_unset() {
            map.serialize_entry("error", &self.error)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMcpServersClientTestResponse {
    pub fn builder() -> GatewayMcpServersClientTestResponseBuilder {
        GatewayMcpServersClientTestResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000837";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpServersClientTestResponseBuilder {
    success: Optional<bool>,
    status_code: Patch<FiniteNumber>,
    response_time_ms: Patch<FiniteNumber>,
    url: Patch<String>,
    server_name: Optional<String>,
    error: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpServersClientTestResponseBuilder {
    pub fn success(mut self, value: Optional<bool>) -> Self {
        self.success = value;
        self
    }
    pub fn status_code(mut self, value: Patch<FiniteNumber>) -> Self {
        self.status_code = value;
        self
    }
    pub fn response_time_ms(mut self, value: Patch<FiniteNumber>) -> Self {
        self.response_time_ms = value;
        self
    }
    pub fn url(mut self, value: Patch<String>) -> Self {
        self.url = value;
        self
    }
    pub fn server_name(mut self, value: Optional<String>) -> Self {
        self.server_name = value;
        self
    }
    pub fn error(mut self, value: Patch<String>) -> Self {
        self.error = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayMcpServersClientTestResponse> {
        Ok(GatewayMcpServersClientTestResponse {
            success: self.success,
            status_code: self.status_code,
            response_time_ms: self.response_time_ms,
            url: self.url,
            server_name: self.server_name,
            error: self.error,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpServersClientTestResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpServersClientTestResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpServersClientTestResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServersClientTestResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayMcpServersClientTestResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServersClientTestResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000955`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayMcpServersClientUpdateCapabilitiesRequest {
    #[serde(rename = "capabilities")]
    pub capabilities: Vec<GatewayMcpServersClientUpdateCapabilitiesRequestCapabilitiesItem>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayMcpServersClientUpdateCapabilitiesRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["capabilities"];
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
        map.serialize_entry("capabilities", &self.capabilities)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMcpServersClientUpdateCapabilitiesRequest {
    pub fn builder() -> GatewayMcpServersClientUpdateCapabilitiesRequestBuilder {
        GatewayMcpServersClientUpdateCapabilitiesRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000955";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpServersClientUpdateCapabilitiesRequestBuilder {
    capabilities: Option<Vec<GatewayMcpServersClientUpdateCapabilitiesRequestCapabilitiesItem>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpServersClientUpdateCapabilitiesRequestBuilder {
    pub fn capabilities(
        mut self,
        value: Vec<GatewayMcpServersClientUpdateCapabilitiesRequestCapabilitiesItem>,
    ) -> Self {
        self.capabilities = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayMcpServersClientUpdateCapabilitiesRequest> {
        Ok(GatewayMcpServersClientUpdateCapabilitiesRequest {
            capabilities: self
                .capabilities
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpServersClientUpdateCapabilitiesRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpServersClientUpdateCapabilitiesRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpServersClientUpdateCapabilitiesRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServersClientUpdateCapabilitiesRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayMcpServersClientUpdateCapabilitiesRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServersClientUpdateCapabilitiesRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000958`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayMcpServersClientUpdateCapabilitiesRequestCapabilitiesItem {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "type")]
    pub r#type: String,
    #[serde(rename = "enabled")]
    pub enabled: bool,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayMcpServersClientUpdateCapabilitiesRequestCapabilitiesItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "type", "enabled"];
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
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("enabled", &self.enabled)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMcpServersClientUpdateCapabilitiesRequestCapabilitiesItem {
    pub fn builder() -> GatewayMcpServersClientUpdateCapabilitiesRequestCapabilitiesItemBuilder {
        GatewayMcpServersClientUpdateCapabilitiesRequestCapabilitiesItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000958";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpServersClientUpdateCapabilitiesRequestCapabilitiesItemBuilder {
    name: Option<String>,
    r#type: Option<String>,
    enabled: Option<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpServersClientUpdateCapabilitiesRequestCapabilitiesItemBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn r#type(mut self, value: String) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayMcpServersClientUpdateCapabilitiesRequestCapabilitiesItem> {
        Ok(
            GatewayMcpServersClientUpdateCapabilitiesRequestCapabilitiesItem {
                name: self
                    .name
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                r#type: self
                    .r#type
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                enabled: self
                    .enabled
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpServersClientUpdateCapabilitiesRequestCapabilitiesItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpServersClientUpdateCapabilitiesRequestCapabilitiesItem::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpServersClientUpdateCapabilitiesRequestCapabilitiesItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayMcpServersClientUpdateCapabilitiesRequestCapabilitiesItemBuilder([REDACTED])",
        )
    }
}
impl fmt::Debug for GatewayMcpServersClientUpdateCapabilitiesRequestCapabilitiesItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServersClientUpdateCapabilitiesRequestCapabilitiesItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000826`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct GatewayMcpServersClientUpdateRequest {
    pub name: Optional<String>,
    pub description: Patch<String>,
    pub tags: Patch<TypedMap<String>>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for GatewayMcpServersClientUpdateRequest {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut tags: Patch<TypedMap<String>> = Default::default();
        if let Some(value) = raw.remove("tags") {
            match crate::json_decode::from_value::<Patch<TypedMap<String>>>(value.clone()) {
                Ok(value) => tags = value,
                Err(_) => {
                    raw.insert("tags".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "name", default)]
            name: Optional<String>,
            #[serde(rename = "description", default)]
            description: Patch<String>,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            name: baseline.name,
            description: baseline.description,
            tags,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for GatewayMcpServersClientUpdateRequest {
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
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.tags.is_unset() {
            map.serialize_entry("tags", &self.tags)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "tags" && !self.tags.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMcpServersClientUpdateRequest {
    pub fn builder() -> GatewayMcpServersClientUpdateRequestBuilder {
        GatewayMcpServersClientUpdateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pk8e5_s000826";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpServersClientUpdateRequestBuilder {
    name: Optional<String>,
    description: Patch<String>,
    tags: Patch<TypedMap<String>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpServersClientUpdateRequestBuilder {
    pub fn name(mut self, value: Optional<String>) -> Self {
        self.name = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn tags(mut self, value: Patch<TypedMap<String>>) -> Self {
        self.tags = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayMcpServersClientUpdateRequest> {
        Ok(GatewayMcpServersClientUpdateRequest {
            name: self.name,
            description: self.description,
            tags: self.tags,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpServersClientUpdateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpServersClientUpdateRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpServersClientUpdateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServersClientUpdateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayMcpServersClientUpdateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServersClientUpdateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000833`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayMcpServersClientUpdateResponse {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayMcpServersClientUpdateResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMcpServersClientUpdateResponse {
    pub fn builder() -> GatewayMcpServersClientUpdateResponseBuilder {
        GatewayMcpServersClientUpdateResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000833";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpServersClientUpdateResponseBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpServersClientUpdateResponseBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayMcpServersClientUpdateResponse> {
        Ok(GatewayMcpServersClientUpdateResponse {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpServersClientUpdateResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpServersClientUpdateResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpServersClientUpdateResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServersClientUpdateResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayMcpServersClientUpdateResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServersClientUpdateResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001001`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayMcpServersClientUpdateUserAccessRequest {
    #[serde(rename = "user_access", default)]
    pub user_access: Optional<Vec<GatewayMcpServersClientUpdateUserAccessRequestUserAccessItem>>,
    #[serde(rename = "default_user_access", default)]
    pub default_user_access: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayMcpServersClientUpdateUserAccessRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["user_access", "default_user_access"];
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
        if !self.user_access.is_unset() {
            map.serialize_entry("user_access", &self.user_access)?;
        }
        if !self.default_user_access.is_unset() {
            map.serialize_entry("default_user_access", &self.default_user_access)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMcpServersClientUpdateUserAccessRequest {
    pub fn builder() -> GatewayMcpServersClientUpdateUserAccessRequestBuilder {
        GatewayMcpServersClientUpdateUserAccessRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001001";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpServersClientUpdateUserAccessRequestBuilder {
    user_access: Optional<Vec<GatewayMcpServersClientUpdateUserAccessRequestUserAccessItem>>,
    default_user_access: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpServersClientUpdateUserAccessRequestBuilder {
    pub fn user_access(
        mut self,
        value: Optional<Vec<GatewayMcpServersClientUpdateUserAccessRequestUserAccessItem>>,
    ) -> Self {
        self.user_access = value;
        self
    }
    pub fn default_user_access(mut self, value: Optional<String>) -> Self {
        self.default_user_access = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayMcpServersClientUpdateUserAccessRequest> {
        Ok(GatewayMcpServersClientUpdateUserAccessRequest {
            user_access: self.user_access,
            default_user_access: self.default_user_access,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpServersClientUpdateUserAccessRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpServersClientUpdateUserAccessRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpServersClientUpdateUserAccessRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServersClientUpdateUserAccessRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayMcpServersClientUpdateUserAccessRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServersClientUpdateUserAccessRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001005`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayMcpServersClientUpdateUserAccessRequestUserAccessItem {
    #[serde(rename = "user_id")]
    pub user_id: String,
    #[serde(rename = "enabled")]
    pub enabled: bool,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayMcpServersClientUpdateUserAccessRequestUserAccessItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["user_id", "enabled"];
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
        map.serialize_entry("user_id", &self.user_id)?;
        map.serialize_entry("enabled", &self.enabled)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMcpServersClientUpdateUserAccessRequestUserAccessItem {
    pub fn builder() -> GatewayMcpServersClientUpdateUserAccessRequestUserAccessItemBuilder {
        GatewayMcpServersClientUpdateUserAccessRequestUserAccessItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001005";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpServersClientUpdateUserAccessRequestUserAccessItemBuilder {
    user_id: Option<String>,
    enabled: Option<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpServersClientUpdateUserAccessRequestUserAccessItemBuilder {
    pub fn user_id(mut self, value: String) -> Self {
        self.user_id = Some(value);
        self
    }
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayMcpServersClientUpdateUserAccessRequestUserAccessItem> {
        Ok(
            GatewayMcpServersClientUpdateUserAccessRequestUserAccessItem {
                user_id: self
                    .user_id
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                enabled: self
                    .enabled
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpServersClientUpdateUserAccessRequestUserAccessItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpServersClientUpdateUserAccessRequestUserAccessItem::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpServersClientUpdateUserAccessRequestUserAccessItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayMcpServersClientUpdateUserAccessRequestUserAccessItemBuilder([REDACTED])",
        )
    }
}
impl fmt::Debug for GatewayMcpServersClientUpdateUserAccessRequestUserAccessItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServersClientUpdateUserAccessRequestUserAccessItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001011`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayMcpServersClientUpdateUserAccessResponse {
    #[serde(rename = "success", default)]
    pub success: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayMcpServersClientUpdateUserAccessResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["success"];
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
        if !self.success.is_unset() {
            map.serialize_entry("success", &self.success)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMcpServersClientUpdateUserAccessResponse {
    pub fn builder() -> GatewayMcpServersClientUpdateUserAccessResponseBuilder {
        GatewayMcpServersClientUpdateUserAccessResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001011";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMcpServersClientUpdateUserAccessResponseBuilder {
    success: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayMcpServersClientUpdateUserAccessResponseBuilder {
    pub fn success(mut self, value: Optional<bool>) -> Self {
        self.success = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayMcpServersClientUpdateUserAccessResponse> {
        Ok(GatewayMcpServersClientUpdateUserAccessResponse {
            success: self.success,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMcpServersClientUpdateUserAccessResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMcpServersClientUpdateUserAccessResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMcpServersClientUpdateUserAccessResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServersClientUpdateUserAccessResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayMcpServersClientUpdateUserAccessResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpServersClientUpdateUserAccessResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006425`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayMcpTransport(String);
impl GatewayMcpTransport {
    pub fn new(value: String) -> Self {
        Self(value)
    }
    pub fn as_inner(&self) -> &String {
        &self.0
    }
    pub fn into_inner(self) -> String {
        self.0
    }
}
impl fmt::Debug for GatewayMcpTransport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMcpTransport([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000384`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayMistralModerationParameters {
    #[serde(rename = "categories")]
    pub categories: Vec<String>,
    #[serde(rename = "timeout", default)]
    pub timeout: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayMistralModerationParameters {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["categories", "timeout"];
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
        map.serialize_entry("categories", &self.categories)?;
        if !self.timeout.is_unset() {
            map.serialize_entry("timeout", &self.timeout)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayMistralModerationParameters {
    pub fn builder() -> GatewayMistralModerationParametersBuilder {
        GatewayMistralModerationParametersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000384";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayMistralModerationParametersBuilder {
    categories: Option<Vec<String>>,
    timeout: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayMistralModerationParametersBuilder {
    pub fn categories(mut self, value: Vec<String>) -> Self {
        self.categories = Some(value);
        self
    }
    pub fn timeout(mut self, value: Optional<FiniteNumber>) -> Self {
        self.timeout = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayMistralModerationParameters> {
        Ok(GatewayMistralModerationParameters {
            categories: self
                .categories
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            timeout: self.timeout,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayMistralModerationParameters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayMistralModerationParameters::parse(value, mode)
    }
}
impl fmt::Debug for GatewayMistralModerationParametersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMistralModerationParametersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayMistralModerationParameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMistralModerationParameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006098`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayModelCalculateConfig {
    #[serde(rename = "request", default)]
    pub request: Optional<GatewayModelPricingCalculation>,
    #[serde(rename = "response", default)]
    pub response: Optional<GatewayModelPricingCalculation>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayModelCalculateConfig {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["request", "response"];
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
        if !self.request.is_unset() {
            map.serialize_entry("request", &self.request)?;
        }
        if !self.response.is_unset() {
            map.serialize_entry("response", &self.response)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayModelCalculateConfig {
    pub fn builder() -> GatewayModelCalculateConfigBuilder {
        GatewayModelCalculateConfigBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006098";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayModelCalculateConfigBuilder {
    request: Optional<GatewayModelPricingCalculation>,
    response: Optional<GatewayModelPricingCalculation>,
    extensions: Extensions<JsonValue>,
}
impl GatewayModelCalculateConfigBuilder {
    pub fn request(mut self, value: Optional<GatewayModelPricingCalculation>) -> Self {
        self.request = value;
        self
    }
    pub fn response(mut self, value: Optional<GatewayModelPricingCalculation>) -> Self {
        self.response = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayModelCalculateConfig> {
        Ok(GatewayModelCalculateConfig {
            request: self.request,
            response: self.response,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayModelCalculateConfig> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayModelCalculateConfig::parse(value, mode)
    }
}
impl fmt::Debug for GatewayModelCalculateConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayModelCalculateConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayModelCalculateConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayModelCalculateConfig([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006102`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayModelFinetuneConfig {
    #[serde(rename = "pay_per_token", default)]
    pub pay_per_token: Optional<GatewayModelTokenPrice>,
    #[serde(rename = "pay_per_hour", default)]
    pub pay_per_hour: Optional<GatewayModelTokenPrice>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayModelFinetuneConfig {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["pay_per_token", "pay_per_hour"];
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
        if !self.pay_per_token.is_unset() {
            map.serialize_entry("pay_per_token", &self.pay_per_token)?;
        }
        if !self.pay_per_hour.is_unset() {
            map.serialize_entry("pay_per_hour", &self.pay_per_hour)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayModelFinetuneConfig {
    pub fn builder() -> GatewayModelFinetuneConfigBuilder {
        GatewayModelFinetuneConfigBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006102";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayModelFinetuneConfigBuilder {
    pay_per_token: Optional<GatewayModelTokenPrice>,
    pay_per_hour: Optional<GatewayModelTokenPrice>,
    extensions: Extensions<JsonValue>,
}
impl GatewayModelFinetuneConfigBuilder {
    pub fn pay_per_token(mut self, value: Optional<GatewayModelTokenPrice>) -> Self {
        self.pay_per_token = value;
        self
    }
    pub fn pay_per_hour(mut self, value: Optional<GatewayModelTokenPrice>) -> Self {
        self.pay_per_hour = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayModelFinetuneConfig> {
        Ok(GatewayModelFinetuneConfig {
            pay_per_token: self.pay_per_token,
            pay_per_hour: self.pay_per_hour,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayModelFinetuneConfig> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayModelFinetuneConfig::parse(value, mode)
    }
}
impl fmt::Debug for GatewayModelFinetuneConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayModelFinetuneConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayModelFinetuneConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayModelFinetuneConfig([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006072`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayModelImagePricing(TypedMap<TypedMap<GatewayModelTokenPrice>>);
impl GatewayModelImagePricing {
    pub fn new(value: TypedMap<TypedMap<GatewayModelTokenPrice>>) -> Self {
        Self(value)
    }
    pub fn as_inner(&self) -> &TypedMap<TypedMap<GatewayModelTokenPrice>> {
        &self.0
    }
    pub fn into_inner(self) -> TypedMap<TypedMap<GatewayModelTokenPrice>> {
        self.0
    }
}
impl fmt::Debug for GatewayModelImagePricing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayModelImagePricing([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006076`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayModelPayAsYouGo {
    #[serde(rename = "request_token", default)]
    pub request_token: Optional<GatewayModelTokenPrice>,
    #[serde(rename = "response_token", default)]
    pub response_token: Optional<GatewayModelTokenPrice>,
    #[serde(rename = "cache_write_input_token", default)]
    pub cache_write_input_token: Optional<GatewayModelTokenPrice>,
    #[serde(rename = "cache_read_input_token", default)]
    pub cache_read_input_token: Optional<GatewayModelTokenPrice>,
    #[serde(rename = "request_audio_token", default)]
    pub request_audio_token: Optional<GatewayModelTokenPrice>,
    #[serde(rename = "response_audio_token", default)]
    pub response_audio_token: Optional<GatewayModelTokenPrice>,
    #[serde(rename = "cache_read_audio_input_token", default)]
    pub cache_read_audio_input_token: Optional<GatewayModelTokenPrice>,
    #[serde(rename = "additional_units", default)]
    pub additional_units: Optional<TypedMap<GatewayModelTokenPrice>>,
    #[serde(rename = "image", default)]
    pub image: Optional<GatewayModelImagePricing>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayModelPayAsYouGo {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "request_token",
            "response_token",
            "cache_write_input_token",
            "cache_read_input_token",
            "request_audio_token",
            "response_audio_token",
            "cache_read_audio_input_token",
            "additional_units",
            "image",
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
        if !self.request_token.is_unset() {
            map.serialize_entry("request_token", &self.request_token)?;
        }
        if !self.response_token.is_unset() {
            map.serialize_entry("response_token", &self.response_token)?;
        }
        if !self.cache_write_input_token.is_unset() {
            map.serialize_entry("cache_write_input_token", &self.cache_write_input_token)?;
        }
        if !self.cache_read_input_token.is_unset() {
            map.serialize_entry("cache_read_input_token", &self.cache_read_input_token)?;
        }
        if !self.request_audio_token.is_unset() {
            map.serialize_entry("request_audio_token", &self.request_audio_token)?;
        }
        if !self.response_audio_token.is_unset() {
            map.serialize_entry("response_audio_token", &self.response_audio_token)?;
        }
        if !self.cache_read_audio_input_token.is_unset() {
            map.serialize_entry(
                "cache_read_audio_input_token",
                &self.cache_read_audio_input_token,
            )?;
        }
        if !self.additional_units.is_unset() {
            map.serialize_entry("additional_units", &self.additional_units)?;
        }
        if !self.image.is_unset() {
            map.serialize_entry("image", &self.image)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayModelPayAsYouGo {
    pub fn builder() -> GatewayModelPayAsYouGoBuilder {
        GatewayModelPayAsYouGoBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006076";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayModelPayAsYouGoBuilder {
    request_token: Optional<GatewayModelTokenPrice>,
    response_token: Optional<GatewayModelTokenPrice>,
    cache_write_input_token: Optional<GatewayModelTokenPrice>,
    cache_read_input_token: Optional<GatewayModelTokenPrice>,
    request_audio_token: Optional<GatewayModelTokenPrice>,
    response_audio_token: Optional<GatewayModelTokenPrice>,
    cache_read_audio_input_token: Optional<GatewayModelTokenPrice>,
    additional_units: Optional<TypedMap<GatewayModelTokenPrice>>,
    image: Optional<GatewayModelImagePricing>,
    extensions: Extensions<JsonValue>,
}
impl GatewayModelPayAsYouGoBuilder {
    pub fn request_token(mut self, value: Optional<GatewayModelTokenPrice>) -> Self {
        self.request_token = value;
        self
    }
    pub fn response_token(mut self, value: Optional<GatewayModelTokenPrice>) -> Self {
        self.response_token = value;
        self
    }
    pub fn cache_write_input_token(mut self, value: Optional<GatewayModelTokenPrice>) -> Self {
        self.cache_write_input_token = value;
        self
    }
    pub fn cache_read_input_token(mut self, value: Optional<GatewayModelTokenPrice>) -> Self {
        self.cache_read_input_token = value;
        self
    }
    pub fn request_audio_token(mut self, value: Optional<GatewayModelTokenPrice>) -> Self {
        self.request_audio_token = value;
        self
    }
    pub fn response_audio_token(mut self, value: Optional<GatewayModelTokenPrice>) -> Self {
        self.response_audio_token = value;
        self
    }
    pub fn cache_read_audio_input_token(mut self, value: Optional<GatewayModelTokenPrice>) -> Self {
        self.cache_read_audio_input_token = value;
        self
    }
    pub fn additional_units(mut self, value: Optional<TypedMap<GatewayModelTokenPrice>>) -> Self {
        self.additional_units = value;
        self
    }
    pub fn image(mut self, value: Optional<GatewayModelImagePricing>) -> Self {
        self.image = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayModelPayAsYouGo> {
        Ok(GatewayModelPayAsYouGo {
            request_token: self.request_token,
            response_token: self.response_token,
            cache_write_input_token: self.cache_write_input_token,
            cache_read_input_token: self.cache_read_input_token,
            request_audio_token: self.request_audio_token,
            response_audio_token: self.response_audio_token,
            cache_read_audio_input_token: self.cache_read_audio_input_token,
            additional_units: self.additional_units,
            image: self.image,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayModelPayAsYouGo> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayModelPayAsYouGo::parse(value, mode)
    }
}
impl fmt::Debug for GatewayModelPayAsYouGoBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayModelPayAsYouGoBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayModelPayAsYouGo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayModelPayAsYouGo([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006089`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayModelPricingCalculation {
    #[serde(rename = "operation", default)]
    pub operation: Optional<GatewayModelPricingCalculationOperation>,
    #[serde(rename = "operands", default)]
    pub operands: Optional<Vec<GatewayModelPricingCalculation>>,
    #[serde(rename = "value", default)]
    pub value: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayModelPricingCalculation {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["operation", "operands", "value"];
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
        if !self.operation.is_unset() {
            map.serialize_entry("operation", &self.operation)?;
        }
        if !self.operands.is_unset() {
            map.serialize_entry("operands", &self.operands)?;
        }
        if !self.value.is_unset() {
            map.serialize_entry("value", &self.value)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayModelPricingCalculation {
    pub fn builder() -> GatewayModelPricingCalculationBuilder {
        GatewayModelPricingCalculationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006089";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayModelPricingCalculationBuilder {
    operation: Optional<GatewayModelPricingCalculationOperation>,
    operands: Optional<Vec<GatewayModelPricingCalculation>>,
    value: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayModelPricingCalculationBuilder {
    pub fn operation(mut self, value: Optional<GatewayModelPricingCalculationOperation>) -> Self {
        self.operation = value;
        self
    }
    pub fn operands(mut self, value: Optional<Vec<GatewayModelPricingCalculation>>) -> Self {
        self.operands = value;
        self
    }
    pub fn value(mut self, value: Optional<String>) -> Self {
        self.value = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayModelPricingCalculation> {
        Ok(GatewayModelPricingCalculation {
            operation: self.operation,
            operands: self.operands,
            value: self.value,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayModelPricingCalculation> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayModelPricingCalculation::parse(value, mode)
    }
}
impl fmt::Debug for GatewayModelPricingCalculationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayModelPricingCalculationBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayModelPricingCalculation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayModelPricingCalculation([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006093`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayModelPricingCalculationOperation {
    Sum,
    Multiply,
    Unknown(String),
}
impl GatewayModelPricingCalculationOperation {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Sum => "sum",
            Self::Multiply => "multiply",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayModelPricingCalculationOperation {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayModelPricingCalculationOperation {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "sum" => Self::Sum,
            "multiply" => Self::Multiply,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayModelPricingCalculationOperation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayModelPricingCalculationOperation([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006106`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayModelPricingConfig {
    #[serde(rename = "pay_as_you_go", default)]
    pub pay_as_you_go: Optional<GatewayModelPayAsYouGo>,
    #[serde(rename = "calculate", default)]
    pub calculate: Optional<GatewayModelCalculateConfig>,
    #[serde(rename = "currency", default)]
    pub currency: Optional<GatewayModelPricingConfigCurrency>,
    #[serde(rename = "finetune_config", default)]
    pub finetune_config: Optional<GatewayModelFinetuneConfig>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayModelPricingConfig {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["pay_as_you_go", "calculate", "currency", "finetune_config"];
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
        if !self.pay_as_you_go.is_unset() {
            map.serialize_entry("pay_as_you_go", &self.pay_as_you_go)?;
        }
        if !self.calculate.is_unset() {
            map.serialize_entry("calculate", &self.calculate)?;
        }
        if !self.currency.is_unset() {
            map.serialize_entry("currency", &self.currency)?;
        }
        if !self.finetune_config.is_unset() {
            map.serialize_entry("finetune_config", &self.finetune_config)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayModelPricingConfig {
    pub fn builder() -> GatewayModelPricingConfigBuilder {
        GatewayModelPricingConfigBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006106";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayModelPricingConfigBuilder {
    pay_as_you_go: Optional<GatewayModelPayAsYouGo>,
    calculate: Optional<GatewayModelCalculateConfig>,
    currency: Optional<GatewayModelPricingConfigCurrency>,
    finetune_config: Optional<GatewayModelFinetuneConfig>,
    extensions: Extensions<JsonValue>,
}
impl GatewayModelPricingConfigBuilder {
    pub fn pay_as_you_go(mut self, value: Optional<GatewayModelPayAsYouGo>) -> Self {
        self.pay_as_you_go = value;
        self
    }
    pub fn calculate(mut self, value: Optional<GatewayModelCalculateConfig>) -> Self {
        self.calculate = value;
        self
    }
    pub fn currency(mut self, value: Optional<GatewayModelPricingConfigCurrency>) -> Self {
        self.currency = value;
        self
    }
    pub fn finetune_config(mut self, value: Optional<GatewayModelFinetuneConfig>) -> Self {
        self.finetune_config = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayModelPricingConfig> {
        Ok(GatewayModelPricingConfig {
            pay_as_you_go: self.pay_as_you_go,
            calculate: self.calculate,
            currency: self.currency,
            finetune_config: self.finetune_config,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayModelPricingConfig> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayModelPricingConfig::parse(value, mode)
    }
}
impl fmt::Debug for GatewayModelPricingConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayModelPricingConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayModelPricingConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayModelPricingConfig([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006111`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayModelPricingConfigCurrency {
    USD,
}
impl GatewayModelPricingConfigCurrency {
    pub fn as_str(&self) -> &str {
        match self {
            Self::USD => "USD",
        }
    }
}
impl Serialize for GatewayModelPricingConfigCurrency {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayModelPricingConfigCurrency {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "USD" => Ok(Self::USD),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayModelPricingConfigCurrency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayModelPricingConfigCurrency([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006068`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayModelTokenPrice {
    #[serde(rename = "price", default)]
    pub price: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayModelTokenPrice {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["price"];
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
        if !self.price.is_unset() {
            map.serialize_entry("price", &self.price)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayModelTokenPrice {
    pub fn builder() -> GatewayModelTokenPriceBuilder {
        GatewayModelTokenPriceBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006068";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayModelTokenPriceBuilder {
    price: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayModelTokenPriceBuilder {
    pub fn price(mut self, value: Optional<FiniteNumber>) -> Self {
        self.price = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayModelTokenPrice> {
        Ok(GatewayModelTokenPrice {
            price: self.price,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayModelTokenPrice> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayModelTokenPrice::parse(value, mode)
    }
}
impl fmt::Debug for GatewayModelTokenPriceBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayModelTokenPriceBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayModelTokenPrice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayModelTokenPrice([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000238`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayModelWhitelistParameters {
    #[serde(rename = "models")]
    pub models: Vec<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayModelWhitelistParameters {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["models"];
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
        map.serialize_entry("models", &self.models)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayModelWhitelistParameters {
    pub fn builder() -> GatewayModelWhitelistParametersBuilder {
        GatewayModelWhitelistParametersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000238";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayModelWhitelistParametersBuilder {
    models: Option<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayModelWhitelistParametersBuilder {
    pub fn models(mut self, value: Vec<String>) -> Self {
        self.models = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayModelWhitelistParameters> {
        Ok(GatewayModelWhitelistParameters {
            models: self
                .models
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayModelWhitelistParameters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayModelWhitelistParameters::parse(value, mode)
    }
}
impl fmt::Debug for GatewayModelWhitelistParametersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayModelWhitelistParametersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayModelWhitelistParameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayModelWhitelistParameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006450`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayMutableMcpCapabilityType {
    Prompt,
    Resource,
    Tool,
    Unknown(String),
}
impl GatewayMutableMcpCapabilityType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Prompt => "prompt",
            Self::Resource => "resource",
            Self::Tool => "tool",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayMutableMcpCapabilityType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayMutableMcpCapabilityType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "prompt" => Self::Prompt,
            "resource" => Self::Resource,
            "tool" => Self::Tool,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayMutableMcpCapabilityType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayMutableMcpCapabilityType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006542`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayOpenAIConfiguration {
    #[serde(rename = "openai_organization", default)]
    pub openai_organization: Optional<String>,
    #[serde(rename = "openai_project", default)]
    pub openai_project: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayOpenAIConfiguration {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["openai_organization", "openai_project"];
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
        if !self.openai_organization.is_unset() {
            map.serialize_entry("openai_organization", &self.openai_organization)?;
        }
        if !self.openai_project.is_unset() {
            map.serialize_entry("openai_project", &self.openai_project)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayOpenAIConfiguration {
    pub fn builder() -> GatewayOpenAIConfigurationBuilder {
        GatewayOpenAIConfigurationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006542";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayOpenAIConfigurationBuilder {
    openai_organization: Optional<String>,
    openai_project: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayOpenAIConfigurationBuilder {
    pub fn openai_organization(mut self, value: Optional<String>) -> Self {
        self.openai_organization = value;
        self
    }
    pub fn openai_project(mut self, value: Optional<String>) -> Self {
        self.openai_project = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayOpenAIConfiguration> {
        Ok(GatewayOpenAIConfiguration {
            openai_organization: self.openai_organization,
            openai_project: self.openai_project,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayOpenAIConfiguration> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayOpenAIConfiguration::parse(value, mode)
    }
}
impl fmt::Debug for GatewayOpenAIConfigurationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayOpenAIConfigurationBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayOpenAIConfiguration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayOpenAIConfiguration([REDACTED])")
    }
}

/// Native generic presence/open-string equivalent.
pub type GatewayOpenValue<T> = OpenString<T>;

/// Native typed contract for frozen schema `s006536`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayOrganisationAuthSettingsUpdateRequest {
    #[serde(rename = "auth_settings", default)]
    pub auth_settings: Optional<GatewayJsonObject>,
    #[serde(rename = "domains", default)]
    pub domains: Optional<Vec<String>>,
    #[serde(rename = "scim_token", default)]
    pub scim_token: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayOrganisationAuthSettingsUpdateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["auth_settings", "domains", "scim_token"];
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
        if !self.auth_settings.is_unset() {
            map.serialize_entry("auth_settings", &self.auth_settings)?;
        }
        if !self.domains.is_unset() {
            map.serialize_entry("domains", &self.domains)?;
        }
        if !self.scim_token.is_unset() {
            map.serialize_entry("scim_token", &self.scim_token)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayOrganisationAuthSettingsUpdateRequest {
    pub fn builder() -> GatewayOrganisationAuthSettingsUpdateRequestBuilder {
        GatewayOrganisationAuthSettingsUpdateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006536";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayOrganisationAuthSettingsUpdateRequestBuilder {
    auth_settings: Optional<GatewayJsonObject>,
    domains: Optional<Vec<String>>,
    scim_token: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayOrganisationAuthSettingsUpdateRequestBuilder {
    pub fn auth_settings(mut self, value: Optional<GatewayJsonObject>) -> Self {
        self.auth_settings = value;
        self
    }
    pub fn domains(mut self, value: Optional<Vec<String>>) -> Self {
        self.domains = value;
        self
    }
    pub fn scim_token(mut self, value: Optional<String>) -> Self {
        self.scim_token = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayOrganisationAuthSettingsUpdateRequest> {
        Ok(GatewayOrganisationAuthSettingsUpdateRequest {
            auth_settings: self.auth_settings,
            domains: self.domains,
            scim_token: self.scim_token,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayOrganisationAuthSettingsUpdateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayOrganisationAuthSettingsUpdateRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayOrganisationAuthSettingsUpdateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayOrganisationAuthSettingsUpdateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayOrganisationAuthSettingsUpdateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayOrganisationAuthSettingsUpdateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000637`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayOrganisationInfo {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "object")]
    pub object: String,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "last_updated_at")]
    pub last_updated_at: String,
    #[serde(rename = "is_first_generation_done")]
    pub is_first_generation_done: FiniteNumber,
    #[serde(rename = "disable_portkey_gateway")]
    pub disable_portkey_gateway: FiniteNumber,
    #[serde(rename = "settings")]
    pub settings: GatewayOrganisationInfoSettings,
    #[serde(rename = "benefits")]
    pub benefits: GatewayOrganisationInfoBenefits,
    #[serde(rename = "subscription")]
    pub subscription: GatewayOrganisationInfoSubscription,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayOrganisationInfo {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "name",
            "object",
            "created_at",
            "last_updated_at",
            "is_first_generation_done",
            "disable_portkey_gateway",
            "settings",
            "benefits",
            "subscription",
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
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("object", &self.object)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("last_updated_at", &self.last_updated_at)?;
        map.serialize_entry("is_first_generation_done", &self.is_first_generation_done)?;
        map.serialize_entry("disable_portkey_gateway", &self.disable_portkey_gateway)?;
        map.serialize_entry("settings", &self.settings)?;
        map.serialize_entry("benefits", &self.benefits)?;
        map.serialize_entry("subscription", &self.subscription)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayOrganisationInfo {
    pub fn builder() -> GatewayOrganisationInfoBuilder {
        GatewayOrganisationInfoBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000637";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayOrganisationInfoBuilder {
    id: Option<String>,
    name: Option<String>,
    object: Option<String>,
    created_at: Option<String>,
    last_updated_at: Option<String>,
    is_first_generation_done: Option<FiniteNumber>,
    disable_portkey_gateway: Option<FiniteNumber>,
    settings: Option<GatewayOrganisationInfoSettings>,
    benefits: Option<GatewayOrganisationInfoBenefits>,
    subscription: Option<GatewayOrganisationInfoSubscription>,
    extensions: Extensions<JsonValue>,
}
impl GatewayOrganisationInfoBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn object(mut self, value: String) -> Self {
        self.object = Some(value);
        self
    }
    pub fn created_at(mut self, value: String) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn last_updated_at(mut self, value: String) -> Self {
        self.last_updated_at = Some(value);
        self
    }
    pub fn is_first_generation_done(mut self, value: FiniteNumber) -> Self {
        self.is_first_generation_done = Some(value);
        self
    }
    pub fn disable_portkey_gateway(mut self, value: FiniteNumber) -> Self {
        self.disable_portkey_gateway = Some(value);
        self
    }
    pub fn settings(mut self, value: GatewayOrganisationInfoSettings) -> Self {
        self.settings = Some(value);
        self
    }
    pub fn benefits(mut self, value: GatewayOrganisationInfoBenefits) -> Self {
        self.benefits = Some(value);
        self
    }
    pub fn subscription(mut self, value: GatewayOrganisationInfoSubscription) -> Self {
        self.subscription = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayOrganisationInfo> {
        Ok(GatewayOrganisationInfo {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            last_updated_at: self
                .last_updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            is_first_generation_done: self
                .is_first_generation_done
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            disable_portkey_gateway: self
                .disable_portkey_gateway
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            settings: self
                .settings
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            benefits: self
                .benefits
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            subscription: self
                .subscription
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayOrganisationInfo> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayOrganisationInfo::parse(value, mode)
    }
}
impl fmt::Debug for GatewayOrganisationInfoBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayOrganisationInfoBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayOrganisationInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayOrganisationInfo([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000659`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayOrganisationInfoBenefits {
    #[serde(rename = "limits")]
    pub limits: TypedMap<FiniteNumber>,
    #[serde(rename = "featureFlags")]
    pub feature_flags: TypedMap<GatewayOrganisationInfoBenefitsFeatureFlagsValue>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayOrganisationInfoBenefits {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["limits", "featureFlags"];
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
        map.serialize_entry("limits", &self.limits)?;
        map.serialize_entry("featureFlags", &self.feature_flags)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayOrganisationInfoBenefits {
    pub fn builder() -> GatewayOrganisationInfoBenefitsBuilder {
        GatewayOrganisationInfoBenefitsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000659";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayOrganisationInfoBenefitsBuilder {
    limits: Option<TypedMap<FiniteNumber>>,
    feature_flags: Option<TypedMap<GatewayOrganisationInfoBenefitsFeatureFlagsValue>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayOrganisationInfoBenefitsBuilder {
    pub fn limits(mut self, value: TypedMap<FiniteNumber>) -> Self {
        self.limits = Some(value);
        self
    }
    pub fn feature_flags(
        mut self,
        value: TypedMap<GatewayOrganisationInfoBenefitsFeatureFlagsValue>,
    ) -> Self {
        self.feature_flags = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayOrganisationInfoBenefits> {
        Ok(GatewayOrganisationInfoBenefits {
            limits: self
                .limits
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            feature_flags: self
                .feature_flags
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayOrganisationInfoBenefits> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayOrganisationInfoBenefits::parse(value, mode)
    }
}
impl fmt::Debug for GatewayOrganisationInfoBenefitsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayOrganisationInfoBenefitsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayOrganisationInfoBenefits {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayOrganisationInfoBenefits([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000666`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayOrganisationInfoBenefitsFeatureFlagsValue {
    Variant1(GatewayOrganisationInfoBenefitsFeatureFlagsValueVariant1),
    Variant2(Vec<String>),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayOrganisationInfoBenefitsFeatureFlagsValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayOrganisationInfoBenefitsFeatureFlagsValue([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000667`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize)]
#[serde(transparent)]
pub struct GatewayOrganisationInfoBenefitsFeatureFlagsValueVariant1(FiniteNumber);
impl GatewayOrganisationInfoBenefitsFeatureFlagsValueVariant1 {
    pub fn new(value: FiniteNumber) -> crate::Result<Self> {
        crate::validation::parse(
            "s000667",
            serde_json::to_value(&value)
                .map_err(|_| crate::Error::new(crate::ErrorKind::Validation))?,
            crate::validation::Mode::Response,
        )?;
        Ok(Self(value))
    }
    pub fn as_inner(&self) -> &FiniteNumber {
        &self.0
    }
    pub fn into_inner(self) -> FiniteNumber {
        self.0
    }
}
impl<'de> Deserialize<'de> for GatewayOrganisationInfoBenefitsFeatureFlagsValueVariant1 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = FiniteNumber::deserialize(d)?;
        Self::new(value).map_err(|_| serde::de::Error::custom("number contract mismatch"))
    }
}
impl fmt::Debug for GatewayOrganisationInfoBenefitsFeatureFlagsValueVariant1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayOrganisationInfoBenefitsFeatureFlagsValueVariant1([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000646`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayOrganisationInfoSettings {
    #[serde(rename = "dashboard_gateway_url")]
    pub dashboard_gateway_url: String,
    #[serde(rename = "dashboard_mcp_gateway_url")]
    pub dashboard_mcp_gateway_url: String,
    #[serde(rename = "debug_log")]
    pub debug_log: FiniteNumber,
    #[serde(rename = "user_api_key_count")]
    pub user_api_key_count: FiniteNumber,
    #[serde(rename = "user_api_key_ttl")]
    pub user_api_key_ttl: FiniteNumber,
    #[serde(rename = "user_api_key_max_ttl")]
    pub user_api_key_max_ttl: FiniteNumber,
    #[serde(rename = "user_key_metadata")]
    pub user_key_metadata: FiniteNumber,
    #[serde(rename = "user_key_metadata_override")]
    pub user_key_metadata_override: FiniteNumber,
    #[serde(rename = "user_api_key_rotation_period", default)]
    pub user_api_key_rotation_period: Patch<JsonValue>,
    #[serde(rename = "user_api_key_auto_create")]
    pub user_api_key_auto_create: bool,
    #[serde(rename = "default_workspace_user_api_key_auto_create")]
    pub default_workspace_user_api_key_auto_create: bool,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayOrganisationInfoSettings {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "dashboard_gateway_url",
            "dashboard_mcp_gateway_url",
            "debug_log",
            "user_api_key_count",
            "user_api_key_ttl",
            "user_api_key_max_ttl",
            "user_key_metadata",
            "user_key_metadata_override",
            "user_api_key_rotation_period",
            "user_api_key_auto_create",
            "default_workspace_user_api_key_auto_create",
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
        map.serialize_entry("dashboard_gateway_url", &self.dashboard_gateway_url)?;
        map.serialize_entry("dashboard_mcp_gateway_url", &self.dashboard_mcp_gateway_url)?;
        map.serialize_entry("debug_log", &self.debug_log)?;
        map.serialize_entry("user_api_key_count", &self.user_api_key_count)?;
        map.serialize_entry("user_api_key_ttl", &self.user_api_key_ttl)?;
        map.serialize_entry("user_api_key_max_ttl", &self.user_api_key_max_ttl)?;
        map.serialize_entry("user_key_metadata", &self.user_key_metadata)?;
        map.serialize_entry(
            "user_key_metadata_override",
            &self.user_key_metadata_override,
        )?;
        if !self.user_api_key_rotation_period.is_unset() {
            map.serialize_entry(
                "user_api_key_rotation_period",
                &self.user_api_key_rotation_period,
            )?;
        }
        map.serialize_entry("user_api_key_auto_create", &self.user_api_key_auto_create)?;
        map.serialize_entry(
            "default_workspace_user_api_key_auto_create",
            &self.default_workspace_user_api_key_auto_create,
        )?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayOrganisationInfoSettings {
    pub fn builder() -> GatewayOrganisationInfoSettingsBuilder {
        GatewayOrganisationInfoSettingsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000646";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayOrganisationInfoSettingsBuilder {
    dashboard_gateway_url: Option<String>,
    dashboard_mcp_gateway_url: Option<String>,
    debug_log: Option<FiniteNumber>,
    user_api_key_count: Option<FiniteNumber>,
    user_api_key_ttl: Option<FiniteNumber>,
    user_api_key_max_ttl: Option<FiniteNumber>,
    user_key_metadata: Option<FiniteNumber>,
    user_key_metadata_override: Option<FiniteNumber>,
    user_api_key_rotation_period: Patch<JsonValue>,
    user_api_key_auto_create: Option<bool>,
    default_workspace_user_api_key_auto_create: Option<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayOrganisationInfoSettingsBuilder {
    pub fn dashboard_gateway_url(mut self, value: String) -> Self {
        self.dashboard_gateway_url = Some(value);
        self
    }
    pub fn dashboard_mcp_gateway_url(mut self, value: String) -> Self {
        self.dashboard_mcp_gateway_url = Some(value);
        self
    }
    pub fn debug_log(mut self, value: FiniteNumber) -> Self {
        self.debug_log = Some(value);
        self
    }
    pub fn user_api_key_count(mut self, value: FiniteNumber) -> Self {
        self.user_api_key_count = Some(value);
        self
    }
    pub fn user_api_key_ttl(mut self, value: FiniteNumber) -> Self {
        self.user_api_key_ttl = Some(value);
        self
    }
    pub fn user_api_key_max_ttl(mut self, value: FiniteNumber) -> Self {
        self.user_api_key_max_ttl = Some(value);
        self
    }
    pub fn user_key_metadata(mut self, value: FiniteNumber) -> Self {
        self.user_key_metadata = Some(value);
        self
    }
    pub fn user_key_metadata_override(mut self, value: FiniteNumber) -> Self {
        self.user_key_metadata_override = Some(value);
        self
    }
    pub fn user_api_key_rotation_period(mut self, value: Patch<JsonValue>) -> Self {
        self.user_api_key_rotation_period = value;
        self
    }
    pub fn user_api_key_auto_create(mut self, value: bool) -> Self {
        self.user_api_key_auto_create = Some(value);
        self
    }
    pub fn default_workspace_user_api_key_auto_create(mut self, value: bool) -> Self {
        self.default_workspace_user_api_key_auto_create = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayOrganisationInfoSettings> {
        Ok(GatewayOrganisationInfoSettings {
            dashboard_gateway_url: self
                .dashboard_gateway_url
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            dashboard_mcp_gateway_url: self
                .dashboard_mcp_gateway_url
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            debug_log: self
                .debug_log
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            user_api_key_count: self
                .user_api_key_count
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            user_api_key_ttl: self
                .user_api_key_ttl
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            user_api_key_max_ttl: self
                .user_api_key_max_ttl
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            user_key_metadata: self
                .user_key_metadata
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            user_key_metadata_override: self
                .user_key_metadata_override
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            user_api_key_rotation_period: self.user_api_key_rotation_period,
            user_api_key_auto_create: self
                .user_api_key_auto_create
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            default_workspace_user_api_key_auto_create: self
                .default_workspace_user_api_key_auto_create
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayOrganisationInfoSettings> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayOrganisationInfoSettings::parse(value, mode)
    }
}
impl fmt::Debug for GatewayOrganisationInfoSettingsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayOrganisationInfoSettingsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayOrganisationInfoSettings {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayOrganisationInfoSettings([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000670`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayOrganisationInfoSubscription {
    #[serde(rename = "type")]
    pub r#type: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayOrganisationInfoSubscription {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "name"];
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
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("name", &self.name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayOrganisationInfoSubscription {
    pub fn builder() -> GatewayOrganisationInfoSubscriptionBuilder {
        GatewayOrganisationInfoSubscriptionBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000670";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayOrganisationInfoSubscriptionBuilder {
    r#type: Option<String>,
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayOrganisationInfoSubscriptionBuilder {
    pub fn r#type(mut self, value: String) -> Self {
        self.r#type = Some(value);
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
    pub fn build(self) -> crate::Result<GatewayOrganisationInfoSubscription> {
        Ok(GatewayOrganisationInfoSubscription {
            r#type: self
                .r#type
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
    ) -> crate::Result<GatewayOrganisationInfoSubscription> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayOrganisationInfoSubscription::parse(value, mode)
    }
}
impl fmt::Debug for GatewayOrganisationInfoSubscriptionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayOrganisationInfoSubscriptionBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayOrganisationInfoSubscription {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayOrganisationInfoSubscription([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006533`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayOrganisationUpdateRequest {
    #[serde(rename = "name", default)]
    pub name: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayOrganisationUpdateRequest {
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
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayOrganisationUpdateRequest {
    pub fn builder() -> GatewayOrganisationUpdateRequestBuilder {
        GatewayOrganisationUpdateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006533";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayOrganisationUpdateRequestBuilder {
    name: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayOrganisationUpdateRequestBuilder {
    pub fn name(mut self, value: Optional<String>) -> Self {
        self.name = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayOrganisationUpdateRequest> {
        Ok(GatewayOrganisationUpdateRequest {
            name: self.name,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayOrganisationUpdateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayOrganisationUpdateRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayOrganisationUpdateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayOrganisationUpdateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayOrganisationUpdateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayOrganisationUpdateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000476`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayPANWPrismaParameters {
    #[serde(rename = "profile_name")]
    pub profile_name: String,
    #[serde(rename = "ai_model", default)]
    pub ai_model: Optional<String>,
    #[serde(rename = "app_user", default)]
    pub app_user: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayPANWPrismaParameters {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["profile_name", "ai_model", "app_user"];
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
        map.serialize_entry("profile_name", &self.profile_name)?;
        if !self.ai_model.is_unset() {
            map.serialize_entry("ai_model", &self.ai_model)?;
        }
        if !self.app_user.is_unset() {
            map.serialize_entry("app_user", &self.app_user)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayPANWPrismaParameters {
    pub fn builder() -> GatewayPANWPrismaParametersBuilder {
        GatewayPANWPrismaParametersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000476";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayPANWPrismaParametersBuilder {
    profile_name: Option<String>,
    ai_model: Optional<String>,
    app_user: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayPANWPrismaParametersBuilder {
    pub fn profile_name(mut self, value: String) -> Self {
        self.profile_name = Some(value);
        self
    }
    pub fn ai_model(mut self, value: Optional<String>) -> Self {
        self.ai_model = value;
        self
    }
    pub fn app_user(mut self, value: Optional<String>) -> Self {
        self.app_user = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayPANWPrismaParameters> {
        Ok(GatewayPANWPrismaParameters {
            profile_name: self
                .profile_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            ai_model: self.ai_model,
            app_user: self.app_user,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayPANWPrismaParameters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayPANWPrismaParameters::parse(value, mode)
    }
}
impl fmt::Debug for GatewayPANWPrismaParametersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayPANWPrismaParametersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayPANWPrismaParameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayPANWPrismaParameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000357`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayPatronusCustomParameters {
    #[serde(rename = "profile")]
    pub profile: String,
    #[serde(rename = "timeout", default)]
    pub timeout: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayPatronusCustomParameters {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["profile", "timeout"];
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
        map.serialize_entry("profile", &self.profile)?;
        if !self.timeout.is_unset() {
            map.serialize_entry("timeout", &self.timeout)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayPatronusCustomParameters {
    pub fn builder() -> GatewayPatronusCustomParametersBuilder {
        GatewayPatronusCustomParametersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000357";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayPatronusCustomParametersBuilder {
    profile: Option<String>,
    timeout: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayPatronusCustomParametersBuilder {
    pub fn profile(mut self, value: String) -> Self {
        self.profile = Some(value);
        self
    }
    pub fn timeout(mut self, value: Optional<FiniteNumber>) -> Self {
        self.timeout = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayPatronusCustomParameters> {
        Ok(GatewayPatronusCustomParameters {
            profile: self
                .profile
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            timeout: self.timeout,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayPatronusCustomParameters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayPatronusCustomParameters::parse(value, mode)
    }
}
impl fmt::Debug for GatewayPatronusCustomParametersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayPatronusCustomParametersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayPatronusCustomParameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayPatronusCustomParameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000351`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayPatronusParameters {
    #[serde(rename = "redact", default)]
    pub redact: Optional<bool>,
    #[serde(rename = "timeout", default)]
    pub timeout: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayPatronusParameters {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["redact", "timeout"];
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
        if !self.redact.is_unset() {
            map.serialize_entry("redact", &self.redact)?;
        }
        if !self.timeout.is_unset() {
            map.serialize_entry("timeout", &self.timeout)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayPatronusParameters {
    pub fn builder() -> GatewayPatronusParametersBuilder {
        GatewayPatronusParametersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000351";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayPatronusParametersBuilder {
    redact: Optional<bool>,
    timeout: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayPatronusParametersBuilder {
    pub fn redact(mut self, value: Optional<bool>) -> Self {
        self.redact = value;
        self
    }
    pub fn timeout(mut self, value: Optional<FiniteNumber>) -> Self {
        self.timeout = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayPatronusParameters> {
        Ok(GatewayPatronusParameters {
            redact: self.redact,
            timeout: self.timeout,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayPatronusParameters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayPatronusParameters::parse(value, mode)
    }
}
impl fmt::Debug for GatewayPatronusParametersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayPatronusParametersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayPatronusParameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayPatronusParameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001972`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayPayAsYouGoPricing {
    #[serde(rename = "request_token", default)]
    pub request_token: Optional<GatewayTokenPricing>,
    #[serde(rename = "response_token", default)]
    pub response_token: Optional<GatewayTokenPricing>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayPayAsYouGoPricing {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["request_token", "response_token"];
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
        if !self.request_token.is_unset() {
            map.serialize_entry("request_token", &self.request_token)?;
        }
        if !self.response_token.is_unset() {
            map.serialize_entry("response_token", &self.response_token)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayPayAsYouGoPricing {
    pub fn builder() -> GatewayPayAsYouGoPricingBuilder {
        GatewayPayAsYouGoPricingBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001972";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayPayAsYouGoPricingBuilder {
    request_token: Optional<GatewayTokenPricing>,
    response_token: Optional<GatewayTokenPricing>,
    extensions: Extensions<JsonValue>,
}
impl GatewayPayAsYouGoPricingBuilder {
    pub fn request_token(mut self, value: Optional<GatewayTokenPricing>) -> Self {
        self.request_token = value;
        self
    }
    pub fn response_token(mut self, value: Optional<GatewayTokenPricing>) -> Self {
        self.response_token = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayPayAsYouGoPricing> {
        Ok(GatewayPayAsYouGoPricing {
            request_token: self.request_token,
            response_token: self.response_token,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayPayAsYouGoPricing> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayPayAsYouGoPricing::parse(value, mode)
    }
}
impl fmt::Debug for GatewayPayAsYouGoPricingBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayPayAsYouGoPricingBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayPayAsYouGoPricing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayPayAsYouGoPricing([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000345`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayPillarScanParameters {
    #[serde(rename = "scanners")]
    pub scanners: Vec<String>,
    #[serde(rename = "timeout", default)]
    pub timeout: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayPillarScanParameters {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["scanners", "timeout"];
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
        map.serialize_entry("scanners", &self.scanners)?;
        if !self.timeout.is_unset() {
            map.serialize_entry("timeout", &self.timeout)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayPillarScanParameters {
    pub fn builder() -> GatewayPillarScanParametersBuilder {
        GatewayPillarScanParametersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000345";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayPillarScanParametersBuilder {
    scanners: Option<Vec<String>>,
    timeout: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayPillarScanParametersBuilder {
    pub fn scanners(mut self, value: Vec<String>) -> Self {
        self.scanners = Some(value);
        self
    }
    pub fn timeout(mut self, value: Optional<FiniteNumber>) -> Self {
        self.timeout = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayPillarScanParameters> {
        Ok(GatewayPillarScanParameters {
            scanners: self
                .scanners
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            timeout: self.timeout,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayPillarScanParameters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayPillarScanParameters::parse(value, mode)
    }
}
impl fmt::Debug for GatewayPillarScanParametersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayPillarScanParametersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayPillarScanParameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayPillarScanParameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007677`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayPlugin {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "integration_id")]
    pub integration_id: String,
    #[serde(rename = "credentials")]
    pub credentials: TypedMap<String>,
    #[serde(rename = "owner_id")]
    pub owner_id: String,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "last_updated_at")]
    pub last_updated_at: String,
    #[serde(rename = "status")]
    pub status: String,
    #[serde(rename = "integration_slug")]
    pub integration_slug: String,
    #[serde(rename = "plugin_provider_id")]
    pub plugin_provider_id: String,
    #[serde(rename = "plugin_provider_slug")]
    pub plugin_provider_slug: String,
    #[serde(rename = "object")]
    pub object: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayPlugin {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "integration_id",
            "credentials",
            "owner_id",
            "created_at",
            "last_updated_at",
            "status",
            "integration_slug",
            "plugin_provider_id",
            "plugin_provider_slug",
            "object",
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
        map.serialize_entry("integration_id", &self.integration_id)?;
        map.serialize_entry("credentials", &self.credentials)?;
        map.serialize_entry("owner_id", &self.owner_id)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("last_updated_at", &self.last_updated_at)?;
        map.serialize_entry("status", &self.status)?;
        map.serialize_entry("integration_slug", &self.integration_slug)?;
        map.serialize_entry("plugin_provider_id", &self.plugin_provider_id)?;
        map.serialize_entry("plugin_provider_slug", &self.plugin_provider_slug)?;
        map.serialize_entry("object", &self.object)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayPlugin {
    pub fn builder() -> GatewayPluginBuilder {
        GatewayPluginBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007677";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayPluginBuilder {
    id: Option<String>,
    integration_id: Option<String>,
    credentials: Option<TypedMap<String>>,
    owner_id: Option<String>,
    created_at: Option<String>,
    last_updated_at: Option<String>,
    status: Option<String>,
    integration_slug: Option<String>,
    plugin_provider_id: Option<String>,
    plugin_provider_slug: Option<String>,
    object: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayPluginBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn integration_id(mut self, value: String) -> Self {
        self.integration_id = Some(value);
        self
    }
    pub fn credentials(mut self, value: TypedMap<String>) -> Self {
        self.credentials = Some(value);
        self
    }
    pub fn owner_id(mut self, value: String) -> Self {
        self.owner_id = Some(value);
        self
    }
    pub fn created_at(mut self, value: String) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn last_updated_at(mut self, value: String) -> Self {
        self.last_updated_at = Some(value);
        self
    }
    pub fn status(mut self, value: String) -> Self {
        self.status = Some(value);
        self
    }
    pub fn integration_slug(mut self, value: String) -> Self {
        self.integration_slug = Some(value);
        self
    }
    pub fn plugin_provider_id(mut self, value: String) -> Self {
        self.plugin_provider_id = Some(value);
        self
    }
    pub fn plugin_provider_slug(mut self, value: String) -> Self {
        self.plugin_provider_slug = Some(value);
        self
    }
    pub fn object(mut self, value: String) -> Self {
        self.object = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayPlugin> {
        Ok(GatewayPlugin {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            integration_id: self
                .integration_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            credentials: self
                .credentials
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            owner_id: self
                .owner_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            last_updated_at: self
                .last_updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            integration_slug: self
                .integration_slug
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            plugin_provider_id: self
                .plugin_provider_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            plugin_provider_slug: self
                .plugin_provider_slug
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<GatewayPlugin> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayPlugin::parse(value, mode)
    }
}
impl fmt::Debug for GatewayPluginBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayPluginBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayPlugin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayPlugin([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006527`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayPluginCreateRequest {
    #[serde(rename = "organisation_id")]
    pub organisation_id: String,
    #[serde(rename = "integration_id")]
    pub integration_id: String,
    #[serde(rename = "credentials")]
    pub credentials: TypedMap<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayPluginCreateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["organisation_id", "integration_id", "credentials"];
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
        map.serialize_entry("organisation_id", &self.organisation_id)?;
        map.serialize_entry("integration_id", &self.integration_id)?;
        map.serialize_entry("credentials", &self.credentials)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayPluginCreateRequest {
    pub fn builder() -> GatewayPluginCreateRequestBuilder {
        GatewayPluginCreateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006527";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayPluginCreateRequestBuilder {
    organisation_id: Option<String>,
    integration_id: Option<String>,
    credentials: Option<TypedMap<String>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayPluginCreateRequestBuilder {
    pub fn organisation_id(mut self, value: String) -> Self {
        self.organisation_id = Some(value);
        self
    }
    pub fn integration_id(mut self, value: String) -> Self {
        self.integration_id = Some(value);
        self
    }
    pub fn credentials(mut self, value: TypedMap<String>) -> Self {
        self.credentials = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayPluginCreateRequest> {
        Ok(GatewayPluginCreateRequest {
            organisation_id: self
                .organisation_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            integration_id: self
                .integration_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            credentials: self
                .credentials
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayPluginCreateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayPluginCreateRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayPluginCreateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayPluginCreateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayPluginCreateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayPluginCreateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000368`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayPortkeyLanguageParameters {
    #[serde(rename = "language", default)]
    pub language: Optional<String>,
    #[serde(rename = "not", default)]
    pub not: Optional<bool>,
    #[serde(rename = "timeout", default)]
    pub timeout: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayPortkeyLanguageParameters {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["language", "not", "timeout"];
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
        if !self.not.is_unset() {
            map.serialize_entry("not", &self.not)?;
        }
        if !self.timeout.is_unset() {
            map.serialize_entry("timeout", &self.timeout)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayPortkeyLanguageParameters {
    pub fn builder() -> GatewayPortkeyLanguageParametersBuilder {
        GatewayPortkeyLanguageParametersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000368";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayPortkeyLanguageParametersBuilder {
    language: Optional<String>,
    not: Optional<bool>,
    timeout: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayPortkeyLanguageParametersBuilder {
    pub fn language(mut self, value: Optional<String>) -> Self {
        self.language = value;
        self
    }
    pub fn not(mut self, value: Optional<bool>) -> Self {
        self.not = value;
        self
    }
    pub fn timeout(mut self, value: Optional<FiniteNumber>) -> Self {
        self.timeout = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayPortkeyLanguageParameters> {
        Ok(GatewayPortkeyLanguageParameters {
            language: self.language,
            not: self.not,
            timeout: self.timeout,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayPortkeyLanguageParameters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayPortkeyLanguageParameters::parse(value, mode)
    }
}
impl fmt::Debug for GatewayPortkeyLanguageParametersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayPortkeyLanguageParametersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayPortkeyLanguageParameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayPortkeyLanguageParameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000362`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayPortkeyModerationParameters {
    #[serde(rename = "categories")]
    pub categories: Vec<String>,
    #[serde(rename = "timeout", default)]
    pub timeout: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayPortkeyModerationParameters {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["categories", "timeout"];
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
        map.serialize_entry("categories", &self.categories)?;
        if !self.timeout.is_unset() {
            map.serialize_entry("timeout", &self.timeout)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayPortkeyModerationParameters {
    pub fn builder() -> GatewayPortkeyModerationParametersBuilder {
        GatewayPortkeyModerationParametersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000362";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayPortkeyModerationParametersBuilder {
    categories: Option<Vec<String>>,
    timeout: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayPortkeyModerationParametersBuilder {
    pub fn categories(mut self, value: Vec<String>) -> Self {
        self.categories = Some(value);
        self
    }
    pub fn timeout(mut self, value: Optional<FiniteNumber>) -> Self {
        self.timeout = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayPortkeyModerationParameters> {
        Ok(GatewayPortkeyModerationParameters {
            categories: self
                .categories
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            timeout: self.timeout,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayPortkeyModerationParameters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayPortkeyModerationParameters::parse(value, mode)
    }
}
impl fmt::Debug for GatewayPortkeyModerationParametersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayPortkeyModerationParametersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayPortkeyModerationParameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayPortkeyModerationParameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000376`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayPortkeyPIIParameters {
    #[serde(rename = "redact", default)]
    pub redact: Optional<bool>,
    #[serde(rename = "categories")]
    pub categories: Vec<String>,
    #[serde(rename = "timeout", default)]
    pub timeout: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayPortkeyPIIParameters {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["redact", "categories", "timeout"];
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
        if !self.redact.is_unset() {
            map.serialize_entry("redact", &self.redact)?;
        }
        map.serialize_entry("categories", &self.categories)?;
        if !self.timeout.is_unset() {
            map.serialize_entry("timeout", &self.timeout)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayPortkeyPIIParameters {
    pub fn builder() -> GatewayPortkeyPIIParametersBuilder {
        GatewayPortkeyPIIParametersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000376";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayPortkeyPIIParametersBuilder {
    redact: Optional<bool>,
    categories: Option<Vec<String>>,
    timeout: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayPortkeyPIIParametersBuilder {
    pub fn redact(mut self, value: Optional<bool>) -> Self {
        self.redact = value;
        self
    }
    pub fn categories(mut self, value: Vec<String>) -> Self {
        self.categories = Some(value);
        self
    }
    pub fn timeout(mut self, value: Optional<FiniteNumber>) -> Self {
        self.timeout = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayPortkeyPIIParameters> {
        Ok(GatewayPortkeyPIIParameters {
            redact: self.redact,
            categories: self
                .categories
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            timeout: self.timeout,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayPortkeyPIIParameters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayPortkeyPIIParameters::parse(value, mode)
    }
}
impl fmt::Debug for GatewayPortkeyPIIParametersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayPortkeyPIIParametersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayPortkeyPIIParameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayPortkeyPIIParameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001964`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayPricingAdjustments(Nullable<GatewayIntegrationPricingAdjustments>);
impl GatewayPricingAdjustments {
    pub fn new(value: Nullable<GatewayIntegrationPricingAdjustments>) -> Self {
        Self(value)
    }
    pub fn as_inner(&self) -> &Nullable<GatewayIntegrationPricingAdjustments> {
        &self.0
    }
    pub fn into_inner(self) -> Nullable<GatewayIntegrationPricingAdjustments> {
        self.0
    }
}
impl fmt::Debug for GatewayPricingAdjustments {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayPricingAdjustments([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002065`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayPricingAdjustmentsRequest(
    Nullable<GatewayIntegrationCreateRequestPricingAdjustments>,
);
impl GatewayPricingAdjustmentsRequest {
    pub fn new(value: Nullable<GatewayIntegrationCreateRequestPricingAdjustments>) -> Self {
        Self(value)
    }
    pub fn as_inner(&self) -> &Nullable<GatewayIntegrationCreateRequestPricingAdjustments> {
        &self.0
    }
    pub fn into_inner(self) -> Nullable<GatewayIntegrationCreateRequestPricingAdjustments> {
        self.0
    }
}
impl fmt::Debug for GatewayPricingAdjustmentsRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayPricingAdjustmentsRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001976`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayPricingConfig {
    #[serde(rename = "type", default)]
    pub r#type: Optional<String>,
    #[serde(rename = "pay_as_you_go", default)]
    pub pay_as_you_go: Optional<GatewayPayAsYouGoPricing>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayPricingConfig {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "pay_as_you_go"];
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
        if !self.pay_as_you_go.is_unset() {
            map.serialize_entry("pay_as_you_go", &self.pay_as_you_go)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayPricingConfig {
    pub fn builder() -> GatewayPricingConfigBuilder {
        GatewayPricingConfigBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001976";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayPricingConfigBuilder {
    r#type: Optional<String>,
    pay_as_you_go: Optional<GatewayPayAsYouGoPricing>,
    extensions: Extensions<JsonValue>,
}
impl GatewayPricingConfigBuilder {
    pub fn r#type(mut self, value: Optional<String>) -> Self {
        self.r#type = value;
        self
    }
    pub fn pay_as_you_go(mut self, value: Optional<GatewayPayAsYouGoPricing>) -> Self {
        self.pay_as_you_go = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayPricingConfig> {
        Ok(GatewayPricingConfig {
            r#type: self.r#type,
            pay_as_you_go: self.pay_as_you_go,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayPricingConfig> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayPricingConfig::parse(value, mode)
    }
}
impl fmt::Debug for GatewayPricingConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayPricingConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayPricingConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayPricingConfig([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002077`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayPricingConfigRequest {
    #[serde(rename = "type", default)]
    pub r#type: Optional<String>,
    #[serde(rename = "pay_as_you_go", default)]
    pub pay_as_you_go: Optional<GatewayRequestPayAsYouGoPricing>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayPricingConfigRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "pay_as_you_go"];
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
        if !self.pay_as_you_go.is_unset() {
            map.serialize_entry("pay_as_you_go", &self.pay_as_you_go)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayPricingConfigRequest {
    pub fn builder() -> GatewayPricingConfigRequestBuilder {
        GatewayPricingConfigRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002077";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayPricingConfigRequestBuilder {
    r#type: Optional<String>,
    pay_as_you_go: Optional<GatewayRequestPayAsYouGoPricing>,
    extensions: Extensions<JsonValue>,
}
impl GatewayPricingConfigRequestBuilder {
    pub fn r#type(mut self, value: Optional<String>) -> Self {
        self.r#type = value;
        self
    }
    pub fn pay_as_you_go(mut self, value: Optional<GatewayRequestPayAsYouGoPricing>) -> Self {
        self.pay_as_you_go = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayPricingConfigRequest> {
        Ok(GatewayPricingConfigRequest {
            r#type: self.r#type,
            pay_as_you_go: self.pay_as_you_go,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayPricingConfigRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayPricingConfigRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayPricingConfigRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayPricingConfigRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayPricingConfigRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayPricingConfigRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001893`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayPricingMultiplier {
    #[serde(rename = "default", default)]
    pub default: Patch<FiniteNumber>,
    #[serde(rename = "request_token", default)]
    pub request_token: Patch<FiniteNumber>,
    #[serde(rename = "response_token", default)]
    pub response_token: Patch<FiniteNumber>,
    #[serde(rename = "cache_read_input_token", default)]
    pub cache_read_input_token: Patch<FiniteNumber>,
    #[serde(rename = "cache_write_input_token", default)]
    pub cache_write_input_token: Patch<FiniteNumber>,
    #[serde(rename = "cache_read_audio_input_token", default)]
    pub cache_read_audio_input_token: Patch<FiniteNumber>,
    #[serde(rename = "request_audio_token", default)]
    pub request_audio_token: Patch<FiniteNumber>,
    #[serde(rename = "response_audio_token", default)]
    pub response_audio_token: Patch<FiniteNumber>,
    #[serde(rename = "reasoning_token", default)]
    pub reasoning_token: Patch<FiniteNumber>,
    #[serde(rename = "prediction_accepted_token", default)]
    pub prediction_accepted_token: Patch<FiniteNumber>,
    #[serde(rename = "prediction_rejected_token", default)]
    pub prediction_rejected_token: Patch<FiniteNumber>,
    #[serde(rename = "request_image_token", default)]
    pub request_image_token: Patch<FiniteNumber>,
    #[serde(rename = "response_image_token", default)]
    pub response_image_token: Patch<FiniteNumber>,
    #[serde(rename = "request_text_token", default)]
    pub request_text_token: Patch<FiniteNumber>,
    #[serde(rename = "response_text_token", default)]
    pub response_text_token: Patch<FiniteNumber>,
    #[serde(rename = "cache_read_image_input_token", default)]
    pub cache_read_image_input_token: Patch<FiniteNumber>,
    #[serde(rename = "cache_read_text_input_token", default)]
    pub cache_read_text_input_token: Patch<FiniteNumber>,
    #[serde(rename = "cache_write_text_input_token", default)]
    pub cache_write_text_input_token: Patch<FiniteNumber>,
    #[serde(rename = "cache_write_image_input_token", default)]
    pub cache_write_image_input_token: Patch<FiniteNumber>,
    #[serde(rename = "image", default)]
    pub image: Patch<GatewayPricingMultiplierImage>,
    #[serde(rename = "additional_units", default)]
    pub additional_units: Patch<GatewayPricingMultiplierAdditionalUnits>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayPricingMultiplier {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "default",
            "request_token",
            "response_token",
            "cache_read_input_token",
            "cache_write_input_token",
            "cache_read_audio_input_token",
            "request_audio_token",
            "response_audio_token",
            "reasoning_token",
            "prediction_accepted_token",
            "prediction_rejected_token",
            "request_image_token",
            "response_image_token",
            "request_text_token",
            "response_text_token",
            "cache_read_image_input_token",
            "cache_read_text_input_token",
            "cache_write_text_input_token",
            "cache_write_image_input_token",
            "image",
            "additional_units",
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
        if !self.default.is_unset() {
            map.serialize_entry("default", &self.default)?;
        }
        if !self.request_token.is_unset() {
            map.serialize_entry("request_token", &self.request_token)?;
        }
        if !self.response_token.is_unset() {
            map.serialize_entry("response_token", &self.response_token)?;
        }
        if !self.cache_read_input_token.is_unset() {
            map.serialize_entry("cache_read_input_token", &self.cache_read_input_token)?;
        }
        if !self.cache_write_input_token.is_unset() {
            map.serialize_entry("cache_write_input_token", &self.cache_write_input_token)?;
        }
        if !self.cache_read_audio_input_token.is_unset() {
            map.serialize_entry(
                "cache_read_audio_input_token",
                &self.cache_read_audio_input_token,
            )?;
        }
        if !self.request_audio_token.is_unset() {
            map.serialize_entry("request_audio_token", &self.request_audio_token)?;
        }
        if !self.response_audio_token.is_unset() {
            map.serialize_entry("response_audio_token", &self.response_audio_token)?;
        }
        if !self.reasoning_token.is_unset() {
            map.serialize_entry("reasoning_token", &self.reasoning_token)?;
        }
        if !self.prediction_accepted_token.is_unset() {
            map.serialize_entry("prediction_accepted_token", &self.prediction_accepted_token)?;
        }
        if !self.prediction_rejected_token.is_unset() {
            map.serialize_entry("prediction_rejected_token", &self.prediction_rejected_token)?;
        }
        if !self.request_image_token.is_unset() {
            map.serialize_entry("request_image_token", &self.request_image_token)?;
        }
        if !self.response_image_token.is_unset() {
            map.serialize_entry("response_image_token", &self.response_image_token)?;
        }
        if !self.request_text_token.is_unset() {
            map.serialize_entry("request_text_token", &self.request_text_token)?;
        }
        if !self.response_text_token.is_unset() {
            map.serialize_entry("response_text_token", &self.response_text_token)?;
        }
        if !self.cache_read_image_input_token.is_unset() {
            map.serialize_entry(
                "cache_read_image_input_token",
                &self.cache_read_image_input_token,
            )?;
        }
        if !self.cache_read_text_input_token.is_unset() {
            map.serialize_entry(
                "cache_read_text_input_token",
                &self.cache_read_text_input_token,
            )?;
        }
        if !self.cache_write_text_input_token.is_unset() {
            map.serialize_entry(
                "cache_write_text_input_token",
                &self.cache_write_text_input_token,
            )?;
        }
        if !self.cache_write_image_input_token.is_unset() {
            map.serialize_entry(
                "cache_write_image_input_token",
                &self.cache_write_image_input_token,
            )?;
        }
        if !self.image.is_unset() {
            map.serialize_entry("image", &self.image)?;
        }
        if !self.additional_units.is_unset() {
            map.serialize_entry("additional_units", &self.additional_units)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayPricingMultiplier {
    pub fn builder() -> GatewayPricingMultiplierBuilder {
        GatewayPricingMultiplierBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001893";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayPricingMultiplierBuilder {
    default: Patch<FiniteNumber>,
    request_token: Patch<FiniteNumber>,
    response_token: Patch<FiniteNumber>,
    cache_read_input_token: Patch<FiniteNumber>,
    cache_write_input_token: Patch<FiniteNumber>,
    cache_read_audio_input_token: Patch<FiniteNumber>,
    request_audio_token: Patch<FiniteNumber>,
    response_audio_token: Patch<FiniteNumber>,
    reasoning_token: Patch<FiniteNumber>,
    prediction_accepted_token: Patch<FiniteNumber>,
    prediction_rejected_token: Patch<FiniteNumber>,
    request_image_token: Patch<FiniteNumber>,
    response_image_token: Patch<FiniteNumber>,
    request_text_token: Patch<FiniteNumber>,
    response_text_token: Patch<FiniteNumber>,
    cache_read_image_input_token: Patch<FiniteNumber>,
    cache_read_text_input_token: Patch<FiniteNumber>,
    cache_write_text_input_token: Patch<FiniteNumber>,
    cache_write_image_input_token: Patch<FiniteNumber>,
    image: Patch<GatewayPricingMultiplierImage>,
    additional_units: Patch<GatewayPricingMultiplierAdditionalUnits>,
    extensions: Extensions<JsonValue>,
}
impl GatewayPricingMultiplierBuilder {
    pub fn with_default(mut self, value: Patch<FiniteNumber>) -> Self {
        self.default = value;
        self
    }
    pub fn request_token(mut self, value: Patch<FiniteNumber>) -> Self {
        self.request_token = value;
        self
    }
    pub fn response_token(mut self, value: Patch<FiniteNumber>) -> Self {
        self.response_token = value;
        self
    }
    pub fn cache_read_input_token(mut self, value: Patch<FiniteNumber>) -> Self {
        self.cache_read_input_token = value;
        self
    }
    pub fn cache_write_input_token(mut self, value: Patch<FiniteNumber>) -> Self {
        self.cache_write_input_token = value;
        self
    }
    pub fn cache_read_audio_input_token(mut self, value: Patch<FiniteNumber>) -> Self {
        self.cache_read_audio_input_token = value;
        self
    }
    pub fn request_audio_token(mut self, value: Patch<FiniteNumber>) -> Self {
        self.request_audio_token = value;
        self
    }
    pub fn response_audio_token(mut self, value: Patch<FiniteNumber>) -> Self {
        self.response_audio_token = value;
        self
    }
    pub fn reasoning_token(mut self, value: Patch<FiniteNumber>) -> Self {
        self.reasoning_token = value;
        self
    }
    pub fn prediction_accepted_token(mut self, value: Patch<FiniteNumber>) -> Self {
        self.prediction_accepted_token = value;
        self
    }
    pub fn prediction_rejected_token(mut self, value: Patch<FiniteNumber>) -> Self {
        self.prediction_rejected_token = value;
        self
    }
    pub fn request_image_token(mut self, value: Patch<FiniteNumber>) -> Self {
        self.request_image_token = value;
        self
    }
    pub fn response_image_token(mut self, value: Patch<FiniteNumber>) -> Self {
        self.response_image_token = value;
        self
    }
    pub fn request_text_token(mut self, value: Patch<FiniteNumber>) -> Self {
        self.request_text_token = value;
        self
    }
    pub fn response_text_token(mut self, value: Patch<FiniteNumber>) -> Self {
        self.response_text_token = value;
        self
    }
    pub fn cache_read_image_input_token(mut self, value: Patch<FiniteNumber>) -> Self {
        self.cache_read_image_input_token = value;
        self
    }
    pub fn cache_read_text_input_token(mut self, value: Patch<FiniteNumber>) -> Self {
        self.cache_read_text_input_token = value;
        self
    }
    pub fn cache_write_text_input_token(mut self, value: Patch<FiniteNumber>) -> Self {
        self.cache_write_text_input_token = value;
        self
    }
    pub fn cache_write_image_input_token(mut self, value: Patch<FiniteNumber>) -> Self {
        self.cache_write_image_input_token = value;
        self
    }
    pub fn image(mut self, value: Patch<GatewayPricingMultiplierImage>) -> Self {
        self.image = value;
        self
    }
    pub fn additional_units(
        mut self,
        value: Patch<GatewayPricingMultiplierAdditionalUnits>,
    ) -> Self {
        self.additional_units = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayPricingMultiplier> {
        Ok(GatewayPricingMultiplier {
            default: self.default,
            request_token: self.request_token,
            response_token: self.response_token,
            cache_read_input_token: self.cache_read_input_token,
            cache_write_input_token: self.cache_write_input_token,
            cache_read_audio_input_token: self.cache_read_audio_input_token,
            request_audio_token: self.request_audio_token,
            response_audio_token: self.response_audio_token,
            reasoning_token: self.reasoning_token,
            prediction_accepted_token: self.prediction_accepted_token,
            prediction_rejected_token: self.prediction_rejected_token,
            request_image_token: self.request_image_token,
            response_image_token: self.response_image_token,
            request_text_token: self.request_text_token,
            response_text_token: self.response_text_token,
            cache_read_image_input_token: self.cache_read_image_input_token,
            cache_read_text_input_token: self.cache_read_text_input_token,
            cache_write_text_input_token: self.cache_write_text_input_token,
            cache_write_image_input_token: self.cache_write_image_input_token,
            image: self.image,
            additional_units: self.additional_units,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayPricingMultiplier> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayPricingMultiplier::parse(value, mode)
    }
}
impl fmt::Debug for GatewayPricingMultiplierBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayPricingMultiplierBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayPricingMultiplier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayPricingMultiplier([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001961`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayPricingMultiplierAdditionalUnits {
    #[serde(flatten)]
    pub extensions: Extensions<OpenValue<Nullable<FiniteNumber>>>,
}
impl Serialize for GatewayPricingMultiplierAdditionalUnits {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayPricingMultiplierAdditionalUnits {
    pub fn builder() -> GatewayPricingMultiplierAdditionalUnitsBuilder {
        GatewayPricingMultiplierAdditionalUnitsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001961";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayPricingMultiplierAdditionalUnitsBuilder {
    extensions: Extensions<OpenValue<Nullable<FiniteNumber>>>,
}
impl GatewayPricingMultiplierAdditionalUnitsBuilder {
    pub fn extension(
        mut self,
        key: impl Into<String>,
        value: OpenValue<Nullable<FiniteNumber>>,
    ) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayPricingMultiplierAdditionalUnits> {
        Ok(GatewayPricingMultiplierAdditionalUnits {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayPricingMultiplierAdditionalUnits> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayPricingMultiplierAdditionalUnits::parse(value, mode)
    }
}
impl fmt::Debug for GatewayPricingMultiplierAdditionalUnitsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayPricingMultiplierAdditionalUnitsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayPricingMultiplierAdditionalUnits {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayPricingMultiplierAdditionalUnits([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001954`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayPricingMultiplierImage {
    #[serde(rename = "default", default)]
    pub default: Patch<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayPricingMultiplierImage {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["default"];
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
        if !self.default.is_unset() {
            map.serialize_entry("default", &self.default)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayPricingMultiplierImage {
    pub fn builder() -> GatewayPricingMultiplierImageBuilder {
        GatewayPricingMultiplierImageBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001954";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayPricingMultiplierImageBuilder {
    default: Patch<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayPricingMultiplierImageBuilder {
    pub fn with_default(mut self, value: Patch<FiniteNumber>) -> Self {
        self.default = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayPricingMultiplierImage> {
        Ok(GatewayPricingMultiplierImage {
            default: self.default,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayPricingMultiplierImage> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayPricingMultiplierImage::parse(value, mode)
    }
}
impl fmt::Debug for GatewayPricingMultiplierImageBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayPricingMultiplierImageBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayPricingMultiplierImage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayPricingMultiplierImage([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000398`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayPromptfooParameters {
    #[serde(rename = "redact", default)]
    pub redact: Optional<bool>,
    #[serde(rename = "timeout", default)]
    pub timeout: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayPromptfooParameters {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["redact", "timeout"];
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
        if !self.redact.is_unset() {
            map.serialize_entry("redact", &self.redact)?;
        }
        if !self.timeout.is_unset() {
            map.serialize_entry("timeout", &self.timeout)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayPromptfooParameters {
    pub fn builder() -> GatewayPromptfooParametersBuilder {
        GatewayPromptfooParametersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000398";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayPromptfooParametersBuilder {
    redact: Optional<bool>,
    timeout: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayPromptfooParametersBuilder {
    pub fn redact(mut self, value: Optional<bool>) -> Self {
        self.redact = value;
        self
    }
    pub fn timeout(mut self, value: Optional<FiniteNumber>) -> Self {
        self.timeout = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayPromptfooParameters> {
        Ok(GatewayPromptfooParameters {
            redact: self.redact,
            timeout: self.timeout,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayPromptfooParameters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayPromptfooParameters::parse(value, mode)
    }
}
impl fmt::Debug for GatewayPromptfooParametersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayPromptfooParametersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayPromptfooParameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayPromptfooParameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007172`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayProvider {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name", default)]
    pub name: Optional<String>,
    #[serde(rename = "slug", default)]
    pub slug: Optional<String>,
    #[serde(rename = "object", default)]
    pub object: Optional<String>,
    #[serde(rename = "integration_id", default)]
    pub integration_id: Optional<String>,
    #[serde(rename = "note", default)]
    pub note: Patch<String>,
    #[serde(rename = "status", default)]
    pub status: Optional<String>,
    #[serde(rename = "usage_limits", default)]
    pub usage_limits: Patch<GatewayProviderUsageLimits>,
    #[serde(rename = "reset_usage", default)]
    pub reset_usage: Patch<GatewayProviderResetUsage>,
    #[serde(rename = "created_at", default)]
    pub created_at: Optional<String>,
    #[serde(rename = "rate_limits", default)]
    pub rate_limits: Patch<Vec<GatewayRateLimit>>,
    #[serde(rename = "expires_at", default)]
    pub expires_at: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayProvider {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "name",
            "slug",
            "object",
            "integration_id",
            "note",
            "status",
            "usage_limits",
            "reset_usage",
            "created_at",
            "rate_limits",
            "expires_at",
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
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.slug.is_unset() {
            map.serialize_entry("slug", &self.slug)?;
        }
        if !self.object.is_unset() {
            map.serialize_entry("object", &self.object)?;
        }
        if !self.integration_id.is_unset() {
            map.serialize_entry("integration_id", &self.integration_id)?;
        }
        if !self.note.is_unset() {
            map.serialize_entry("note", &self.note)?;
        }
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        if !self.usage_limits.is_unset() {
            map.serialize_entry("usage_limits", &self.usage_limits)?;
        }
        if !self.reset_usage.is_unset() {
            map.serialize_entry("reset_usage", &self.reset_usage)?;
        }
        if !self.created_at.is_unset() {
            map.serialize_entry("created_at", &self.created_at)?;
        }
        if !self.rate_limits.is_unset() {
            map.serialize_entry("rate_limits", &self.rate_limits)?;
        }
        if !self.expires_at.is_unset() {
            map.serialize_entry("expires_at", &self.expires_at)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayProvider {
    pub fn builder() -> GatewayProviderBuilder {
        GatewayProviderBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007172";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayProviderBuilder {
    id: Option<String>,
    name: Optional<String>,
    slug: Optional<String>,
    object: Optional<String>,
    integration_id: Optional<String>,
    note: Patch<String>,
    status: Optional<String>,
    usage_limits: Patch<GatewayProviderUsageLimits>,
    reset_usage: Patch<GatewayProviderResetUsage>,
    created_at: Optional<String>,
    rate_limits: Patch<Vec<GatewayRateLimit>>,
    expires_at: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayProviderBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn name(mut self, value: Optional<String>) -> Self {
        self.name = value;
        self
    }
    pub fn slug(mut self, value: Optional<String>) -> Self {
        self.slug = value;
        self
    }
    pub fn object(mut self, value: Optional<String>) -> Self {
        self.object = value;
        self
    }
    pub fn integration_id(mut self, value: Optional<String>) -> Self {
        self.integration_id = value;
        self
    }
    pub fn note(mut self, value: Patch<String>) -> Self {
        self.note = value;
        self
    }
    pub fn status(mut self, value: Optional<String>) -> Self {
        self.status = value;
        self
    }
    pub fn usage_limits(mut self, value: Patch<GatewayProviderUsageLimits>) -> Self {
        self.usage_limits = value;
        self
    }
    pub fn reset_usage(mut self, value: Patch<GatewayProviderResetUsage>) -> Self {
        self.reset_usage = value;
        self
    }
    pub fn created_at(mut self, value: Optional<String>) -> Self {
        self.created_at = value;
        self
    }
    pub fn rate_limits(mut self, value: Patch<Vec<GatewayRateLimit>>) -> Self {
        self.rate_limits = value;
        self
    }
    pub fn expires_at(mut self, value: Patch<String>) -> Self {
        self.expires_at = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayProvider> {
        Ok(GatewayProvider {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self.name,
            slug: self.slug,
            object: self.object,
            integration_id: self.integration_id,
            note: self.note,
            status: self.status,
            usage_limits: self.usage_limits,
            reset_usage: self.reset_usage,
            created_at: self.created_at,
            rate_limits: self.rate_limits,
            expires_at: self.expires_at,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<GatewayProvider> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayProvider::parse(value, mode)
    }
}
impl fmt::Debug for GatewayProviderBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayProviderBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayProvider([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006263`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayProviderCreateRequest {
    #[serde(rename = "workspace_id")]
    pub workspace_id: String,
    #[serde(rename = "ai_provider_id")]
    pub ai_provider_id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "integration_id")]
    pub integration_id: String,
    #[serde(rename = "slug")]
    pub slug: String,
    #[serde(rename = "note", default)]
    pub note: Patch<String>,
    #[serde(rename = "usage_limits", default)]
    pub usage_limits: Patch<GatewayUsageLimitInput>,
    #[serde(rename = "rate_limits", default)]
    pub rate_limits: Patch<GatewayRateLimitInput>,
    #[serde(rename = "expires_at", default)]
    pub expires_at: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayProviderCreateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "workspace_id",
            "ai_provider_id",
            "name",
            "integration_id",
            "slug",
            "note",
            "usage_limits",
            "rate_limits",
            "expires_at",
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
        map.serialize_entry("workspace_id", &self.workspace_id)?;
        map.serialize_entry("ai_provider_id", &self.ai_provider_id)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("integration_id", &self.integration_id)?;
        map.serialize_entry("slug", &self.slug)?;
        if !self.note.is_unset() {
            map.serialize_entry("note", &self.note)?;
        }
        if !self.usage_limits.is_unset() {
            map.serialize_entry("usage_limits", &self.usage_limits)?;
        }
        if !self.rate_limits.is_unset() {
            map.serialize_entry("rate_limits", &self.rate_limits)?;
        }
        if !self.expires_at.is_unset() {
            map.serialize_entry("expires_at", &self.expires_at)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayProviderCreateRequest {
    pub fn builder() -> GatewayProviderCreateRequestBuilder {
        GatewayProviderCreateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006263";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayProviderCreateRequestBuilder {
    workspace_id: Option<String>,
    ai_provider_id: Option<String>,
    name: Option<String>,
    integration_id: Option<String>,
    slug: Option<String>,
    note: Patch<String>,
    usage_limits: Patch<GatewayUsageLimitInput>,
    rate_limits: Patch<GatewayRateLimitInput>,
    expires_at: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayProviderCreateRequestBuilder {
    pub fn workspace_id(mut self, value: String) -> Self {
        self.workspace_id = Some(value);
        self
    }
    pub fn ai_provider_id(mut self, value: String) -> Self {
        self.ai_provider_id = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn integration_id(mut self, value: String) -> Self {
        self.integration_id = Some(value);
        self
    }
    pub fn slug(mut self, value: String) -> Self {
        self.slug = Some(value);
        self
    }
    pub fn note(mut self, value: Patch<String>) -> Self {
        self.note = value;
        self
    }
    pub fn usage_limits(mut self, value: Patch<GatewayUsageLimitInput>) -> Self {
        self.usage_limits = value;
        self
    }
    pub fn rate_limits(mut self, value: Patch<GatewayRateLimitInput>) -> Self {
        self.rate_limits = value;
        self
    }
    pub fn expires_at(mut self, value: Patch<String>) -> Self {
        self.expires_at = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayProviderCreateRequest> {
        Ok(GatewayProviderCreateRequest {
            workspace_id: self
                .workspace_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            ai_provider_id: self
                .ai_provider_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            integration_id: self
                .integration_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            slug: self
                .slug
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            note: self.note,
            usage_limits: self.usage_limits,
            rate_limits: self.rate_limits,
            expires_at: self.expires_at,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayProviderCreateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayProviderCreateRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayProviderCreateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayProviderCreateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayProviderCreateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayProviderCreateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007248`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayProviderCreateResponse {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "slug")]
    pub slug: String,
    #[serde(rename = "object")]
    pub object: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayProviderCreateResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "slug", "object"];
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
        map.serialize_entry("slug", &self.slug)?;
        map.serialize_entry("object", &self.object)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayProviderCreateResponse {
    pub fn builder() -> GatewayProviderCreateResponseBuilder {
        GatewayProviderCreateResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007248";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayProviderCreateResponseBuilder {
    id: Option<String>,
    slug: Option<String>,
    object: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayProviderCreateResponseBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn slug(mut self, value: String) -> Self {
        self.slug = Some(value);
        self
    }
    pub fn object(mut self, value: String) -> Self {
        self.object = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayProviderCreateResponse> {
        Ok(GatewayProviderCreateResponse {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            slug: self
                .slug
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayProviderCreateResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayProviderCreateResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayProviderCreateResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayProviderCreateResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayProviderCreateResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayProviderCreateResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007214`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayProviderDetail {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "ai_provider_name")]
    pub ai_provider_name: String,
    #[serde(rename = "model_config")]
    pub model_config: TypedMap<JsonValue>,
    #[serde(rename = "key")]
    pub key: String,
    #[serde(rename = "masked_api_key")]
    pub masked_api_key: String,
    #[serde(rename = "slug")]
    pub slug: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "usage_limits")]
    pub usage_limits: Nullable<GatewayProviderDetailUsageLimits>,
    #[serde(rename = "status")]
    pub status: String,
    #[serde(rename = "note")]
    pub note: Nullable<String>,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "expires_at")]
    pub expires_at: Nullable<String>,
    #[serde(rename = "last_reset_at")]
    pub last_reset_at: Nullable<String>,
    #[serde(rename = "rate_limits")]
    pub rate_limits: Vec<GatewayRateLimit>,
    #[serde(rename = "reset_usage", default)]
    pub reset_usage: Patch<GatewayProviderDetailResetUsage>,
    #[serde(rename = "integration_id")]
    pub integration_id: String,
    #[serde(rename = "tags", default)]
    pub tags: Patch<JsonValue>,
    #[serde(rename = "secret_mappings", default)]
    pub secret_mappings: Optional<Vec<GatewayCatalogSecretMapping>>,
    #[serde(rename = "object")]
    pub object: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayProviderDetail {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "ai_provider_name",
            "model_config",
            "key",
            "masked_api_key",
            "slug",
            "name",
            "usage_limits",
            "status",
            "note",
            "created_at",
            "expires_at",
            "last_reset_at",
            "rate_limits",
            "reset_usage",
            "integration_id",
            "tags",
            "secret_mappings",
            "object",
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
        map.serialize_entry("ai_provider_name", &self.ai_provider_name)?;
        map.serialize_entry("model_config", &self.model_config)?;
        map.serialize_entry("key", &self.key)?;
        map.serialize_entry("masked_api_key", &self.masked_api_key)?;
        map.serialize_entry("slug", &self.slug)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("usage_limits", &self.usage_limits)?;
        map.serialize_entry("status", &self.status)?;
        map.serialize_entry("note", &self.note)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("expires_at", &self.expires_at)?;
        map.serialize_entry("last_reset_at", &self.last_reset_at)?;
        map.serialize_entry("rate_limits", &self.rate_limits)?;
        if !self.reset_usage.is_unset() {
            map.serialize_entry("reset_usage", &self.reset_usage)?;
        }
        map.serialize_entry("integration_id", &self.integration_id)?;
        if !self.tags.is_unset() {
            map.serialize_entry("tags", &self.tags)?;
        }
        if !self.secret_mappings.is_unset() {
            map.serialize_entry("secret_mappings", &self.secret_mappings)?;
        }
        map.serialize_entry("object", &self.object)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayProviderDetail {
    pub fn builder() -> GatewayProviderDetailBuilder {
        GatewayProviderDetailBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007214";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayProviderDetailBuilder {
    id: Option<String>,
    ai_provider_name: Option<String>,
    model_config: Option<TypedMap<JsonValue>>,
    key: Option<String>,
    masked_api_key: Option<String>,
    slug: Option<String>,
    name: Option<String>,
    usage_limits: Option<Nullable<GatewayProviderDetailUsageLimits>>,
    status: Option<String>,
    note: Option<Nullable<String>>,
    created_at: Option<String>,
    expires_at: Option<Nullable<String>>,
    last_reset_at: Option<Nullable<String>>,
    rate_limits: Option<Vec<GatewayRateLimit>>,
    reset_usage: Patch<GatewayProviderDetailResetUsage>,
    integration_id: Option<String>,
    tags: Patch<JsonValue>,
    secret_mappings: Optional<Vec<GatewayCatalogSecretMapping>>,
    object: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayProviderDetailBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn ai_provider_name(mut self, value: String) -> Self {
        self.ai_provider_name = Some(value);
        self
    }
    pub fn model_config(mut self, value: TypedMap<JsonValue>) -> Self {
        self.model_config = Some(value);
        self
    }
    pub fn key(mut self, value: String) -> Self {
        self.key = Some(value);
        self
    }
    pub fn masked_api_key(mut self, value: String) -> Self {
        self.masked_api_key = Some(value);
        self
    }
    pub fn slug(mut self, value: String) -> Self {
        self.slug = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn usage_limits(mut self, value: Nullable<GatewayProviderDetailUsageLimits>) -> Self {
        self.usage_limits = Some(value);
        self
    }
    pub fn status(mut self, value: String) -> Self {
        self.status = Some(value);
        self
    }
    pub fn note(mut self, value: Nullable<String>) -> Self {
        self.note = Some(value);
        self
    }
    pub fn created_at(mut self, value: String) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn expires_at(mut self, value: Nullable<String>) -> Self {
        self.expires_at = Some(value);
        self
    }
    pub fn last_reset_at(mut self, value: Nullable<String>) -> Self {
        self.last_reset_at = Some(value);
        self
    }
    pub fn rate_limits(mut self, value: Vec<GatewayRateLimit>) -> Self {
        self.rate_limits = Some(value);
        self
    }
    pub fn reset_usage(mut self, value: Patch<GatewayProviderDetailResetUsage>) -> Self {
        self.reset_usage = value;
        self
    }
    pub fn integration_id(mut self, value: String) -> Self {
        self.integration_id = Some(value);
        self
    }
    pub fn tags(mut self, value: Patch<JsonValue>) -> Self {
        self.tags = value;
        self
    }
    pub fn secret_mappings(mut self, value: Optional<Vec<GatewayCatalogSecretMapping>>) -> Self {
        self.secret_mappings = value;
        self
    }
    pub fn object(mut self, value: String) -> Self {
        self.object = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayProviderDetail> {
        Ok(GatewayProviderDetail {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            ai_provider_name: self
                .ai_provider_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            model_config: self
                .model_config
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            key: self
                .key
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            masked_api_key: self
                .masked_api_key
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            slug: self
                .slug
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            usage_limits: self
                .usage_limits
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            note: self
                .note
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            expires_at: self
                .expires_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            last_reset_at: self
                .last_reset_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rate_limits: self
                .rate_limits
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            reset_usage: self.reset_usage,
            integration_id: self
                .integration_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tags: self.tags,
            secret_mappings: self.secret_mappings,
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayProviderDetail> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayProviderDetail::parse(value, mode)
    }
}
impl fmt::Debug for GatewayProviderDetailBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayProviderDetailBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayProviderDetail {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayProviderDetail([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007239`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayProviderDetailResetUsage {
    Variant1(GatewayProviderDetailResetUsageVariant1),
    Variant2(bool),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayProviderDetailResetUsage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayProviderDetailResetUsage([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007240`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize)]
#[serde(transparent)]
pub struct GatewayProviderDetailResetUsageVariant1(FiniteNumber);
impl GatewayProviderDetailResetUsageVariant1 {
    pub fn new(value: FiniteNumber) -> crate::Result<Self> {
        crate::validation::parse(
            "s007240",
            serde_json::to_value(&value)
                .map_err(|_| crate::Error::new(crate::ErrorKind::Validation))?,
            crate::validation::Mode::Response,
        )?;
        Ok(Self(value))
    }
    pub fn as_inner(&self) -> &FiniteNumber {
        &self.0
    }
    pub fn into_inner(self) -> FiniteNumber {
        self.0
    }
}
impl<'de> Deserialize<'de> for GatewayProviderDetailResetUsageVariant1 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = FiniteNumber::deserialize(d)?;
        Self::new(value).map_err(|_| serde::de::Error::custom("number contract mismatch"))
    }
}
impl fmt::Debug for GatewayProviderDetailResetUsageVariant1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayProviderDetailResetUsageVariant1([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007226`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayProviderDetailUsageLimits {
    Variant1(GatewayUsageLimit),
    Variant2(Vec<GatewayUsageLimit>),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayProviderDetailUsageLimits {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayProviderDetailUsageLimits([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007194`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayProviderResetUsage {
    Variant1(GatewayProviderResetUsageVariant1),
    Variant2(bool),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayProviderResetUsage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayProviderResetUsage([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007195`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize)]
#[serde(transparent)]
pub struct GatewayProviderResetUsageVariant1(FiniteNumber);
impl GatewayProviderResetUsageVariant1 {
    pub fn new(value: FiniteNumber) -> crate::Result<Self> {
        crate::validation::parse(
            "s007195",
            serde_json::to_value(&value)
                .map_err(|_| crate::Error::new(crate::ErrorKind::Validation))?,
            crate::validation::Mode::Response,
        )?;
        Ok(Self(value))
    }
    pub fn as_inner(&self) -> &FiniteNumber {
        &self.0
    }
    pub fn into_inner(self) -> FiniteNumber {
        self.0
    }
}
impl<'de> Deserialize<'de> for GatewayProviderResetUsageVariant1 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = FiniteNumber::deserialize(d)?;
        Self::new(value).map_err(|_| serde::de::Error::custom("number contract mismatch"))
    }
}
impl fmt::Debug for GatewayProviderResetUsageVariant1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayProviderResetUsageVariant1([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006274`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayProviderUpdateRequest {
    #[serde(rename = "name", default)]
    pub name: Optional<String>,
    #[serde(rename = "note", default)]
    pub note: Patch<String>,
    #[serde(rename = "usage_limits", default)]
    pub usage_limits: Patch<GatewayUsageLimitInput>,
    #[serde(rename = "rate_limits", default)]
    pub rate_limits: Patch<GatewayRateLimitInput>,
    #[serde(rename = "expires_at", default)]
    pub expires_at: Patch<String>,
    #[serde(rename = "reset_usage", default)]
    pub reset_usage: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayProviderUpdateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "name",
            "note",
            "usage_limits",
            "rate_limits",
            "expires_at",
            "reset_usage",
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
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.note.is_unset() {
            map.serialize_entry("note", &self.note)?;
        }
        if !self.usage_limits.is_unset() {
            map.serialize_entry("usage_limits", &self.usage_limits)?;
        }
        if !self.rate_limits.is_unset() {
            map.serialize_entry("rate_limits", &self.rate_limits)?;
        }
        if !self.expires_at.is_unset() {
            map.serialize_entry("expires_at", &self.expires_at)?;
        }
        if !self.reset_usage.is_unset() {
            map.serialize_entry("reset_usage", &self.reset_usage)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayProviderUpdateRequest {
    pub fn builder() -> GatewayProviderUpdateRequestBuilder {
        GatewayProviderUpdateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006274";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayProviderUpdateRequestBuilder {
    name: Optional<String>,
    note: Patch<String>,
    usage_limits: Patch<GatewayUsageLimitInput>,
    rate_limits: Patch<GatewayRateLimitInput>,
    expires_at: Patch<String>,
    reset_usage: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayProviderUpdateRequestBuilder {
    pub fn name(mut self, value: Optional<String>) -> Self {
        self.name = value;
        self
    }
    pub fn note(mut self, value: Patch<String>) -> Self {
        self.note = value;
        self
    }
    pub fn usage_limits(mut self, value: Patch<GatewayUsageLimitInput>) -> Self {
        self.usage_limits = value;
        self
    }
    pub fn rate_limits(mut self, value: Patch<GatewayRateLimitInput>) -> Self {
        self.rate_limits = value;
        self
    }
    pub fn expires_at(mut self, value: Patch<String>) -> Self {
        self.expires_at = value;
        self
    }
    pub fn reset_usage(mut self, value: Optional<bool>) -> Self {
        self.reset_usage = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayProviderUpdateRequest> {
        Ok(GatewayProviderUpdateRequest {
            name: self.name,
            note: self.note,
            usage_limits: self.usage_limits,
            rate_limits: self.rate_limits,
            expires_at: self.expires_at,
            reset_usage: self.reset_usage,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayProviderUpdateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayProviderUpdateRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayProviderUpdateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayProviderUpdateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayProviderUpdateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayProviderUpdateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007190`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayProviderUsageLimits {
    Variant1(GatewayUsageLimit),
    Variant2(Vec<GatewayUsageLimit>),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayProviderUsageLimits {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayProviderUsageLimits([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006649`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayRateLimit {
    #[serde(rename = "type", default)]
    pub r#type: Optional<String>,
    #[serde(rename = "unit", default)]
    pub unit: Optional<String>,
    #[serde(rename = "value", default)]
    pub value: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayRateLimit {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "unit", "value"];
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
        if !self.unit.is_unset() {
            map.serialize_entry("unit", &self.unit)?;
        }
        if !self.value.is_unset() {
            map.serialize_entry("value", &self.value)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayRateLimit {
    pub fn builder() -> GatewayRateLimitBuilder {
        GatewayRateLimitBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006649";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayRateLimitBuilder {
    r#type: Optional<String>,
    unit: Optional<String>,
    value: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayRateLimitBuilder {
    pub fn r#type(mut self, value: Optional<String>) -> Self {
        self.r#type = value;
        self
    }
    pub fn unit(mut self, value: Optional<String>) -> Self {
        self.unit = value;
        self
    }
    pub fn value(mut self, value: Optional<FiniteNumber>) -> Self {
        self.value = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayRateLimit> {
        Ok(GatewayRateLimit {
            r#type: self.r#type,
            unit: self.unit,
            value: self.value,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<GatewayRateLimit> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayRateLimit::parse(value, mode)
    }
}
impl fmt::Debug for GatewayRateLimitBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRateLimitBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayRateLimit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRateLimit([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006124`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayRateLimitInput {
    #[serde(rename = "type")]
    pub r#type: GatewayRateLimitType,
    #[serde(rename = "unit")]
    pub unit: GatewayRateLimitUnit,
    #[serde(rename = "value")]
    pub value: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayRateLimitInput {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "unit", "value"];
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
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("unit", &self.unit)?;
        map.serialize_entry("value", &self.value)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayRateLimitInput {
    pub fn builder() -> GatewayRateLimitInputBuilder {
        GatewayRateLimitInputBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006124";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayRateLimitInputBuilder {
    r#type: Option<GatewayRateLimitType>,
    unit: Option<GatewayRateLimitUnit>,
    value: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayRateLimitInputBuilder {
    pub fn r#type(mut self, value: GatewayRateLimitType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn unit(mut self, value: GatewayRateLimitUnit) -> Self {
        self.unit = Some(value);
        self
    }
    pub fn value(mut self, value: FiniteNumber) -> Self {
        self.value = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayRateLimitInput> {
        Ok(GatewayRateLimitInput {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            unit: self
                .unit
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            value: self
                .value
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayRateLimitInput> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayRateLimitInput::parse(value, mode)
    }
}
impl fmt::Debug for GatewayRateLimitInputBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRateLimitInputBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayRateLimitInput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRateLimitInput([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006126`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayRateLimitType(String);
impl GatewayRateLimitType {
    pub fn new(value: String) -> Self {
        Self(value)
    }
    pub fn as_inner(&self) -> &String {
        &self.0
    }
    pub fn into_inner(self) -> String {
        self.0
    }
}
impl fmt::Debug for GatewayRateLimitType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRateLimitType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006127`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayRateLimitUnit(String);
impl GatewayRateLimitUnit {
    pub fn new(value: String) -> Self {
        Self(value)
    }
    pub fn as_inner(&self) -> &String {
        &self.0
    }
    pub fn into_inner(self) -> String {
        self.0
    }
}
impl fmt::Debug for GatewayRateLimitUnit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRateLimitUnit([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001320`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayRateLimitsClientDeleteResponse {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayRateLimitsClientDeleteResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayRateLimitsClientDeleteResponse {
    pub fn builder() -> GatewayRateLimitsClientDeleteResponseBuilder {
        GatewayRateLimitsClientDeleteResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001320";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayRateLimitsClientDeleteResponseBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayRateLimitsClientDeleteResponseBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayRateLimitsClientDeleteResponse> {
        Ok(GatewayRateLimitsClientDeleteResponse {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayRateLimitsClientDeleteResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayRateLimitsClientDeleteResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayRateLimitsClientDeleteResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRateLimitsClientDeleteResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayRateLimitsClientDeleteResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRateLimitsClientDeleteResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001299`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayRateLimitsClientGetOptions {
    #[serde(rename = "status", default)]
    pub status: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayRateLimitsClientGetOptions {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["status"];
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
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayRateLimitsClientGetOptions {
    pub fn builder() -> GatewayRateLimitsClientGetOptionsBuilder {
        GatewayRateLimitsClientGetOptionsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001299";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayRateLimitsClientGetOptionsBuilder {
    status: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayRateLimitsClientGetOptionsBuilder {
    pub fn status(mut self, value: Optional<String>) -> Self {
        self.status = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayRateLimitsClientGetOptions> {
        Ok(GatewayRateLimitsClientGetOptions {
            status: self.status,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayRateLimitsClientGetOptions> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayRateLimitsClientGetOptions::parse(value, mode)
    }
}
impl fmt::Debug for GatewayRateLimitsClientGetOptionsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRateLimitsClientGetOptionsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayRateLimitsClientGetOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRateLimitsClientGetOptions([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001303`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayRateLimitsClientGetResponse {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "conditions", default)]
    pub conditions: Optional<Vec<GatewayCondition>>,
    #[serde(rename = "group_by", default)]
    pub group_by: Optional<Vec<GatewayGroupBy>>,
    #[serde(rename = "type")]
    pub r#type: String,
    #[serde(rename = "unit")]
    pub unit: String,
    #[serde(rename = "value")]
    pub value: FiniteNumber,
    #[serde(rename = "status")]
    pub status: String,
    #[serde(rename = "workspace_id")]
    pub workspace_id: String,
    #[serde(rename = "organisation_id")]
    pub organisation_id: String,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "last_updated_at")]
    pub last_updated_at: String,
    #[serde(rename = "target", default)]
    pub target: Optional<String>,
    #[serde(rename = "object", default)]
    pub object: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayRateLimitsClientGetResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "name",
            "conditions",
            "group_by",
            "type",
            "unit",
            "value",
            "status",
            "workspace_id",
            "organisation_id",
            "created_at",
            "last_updated_at",
            "target",
            "object",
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
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.conditions.is_unset() {
            map.serialize_entry("conditions", &self.conditions)?;
        }
        if !self.group_by.is_unset() {
            map.serialize_entry("group_by", &self.group_by)?;
        }
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("unit", &self.unit)?;
        map.serialize_entry("value", &self.value)?;
        map.serialize_entry("status", &self.status)?;
        map.serialize_entry("workspace_id", &self.workspace_id)?;
        map.serialize_entry("organisation_id", &self.organisation_id)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("last_updated_at", &self.last_updated_at)?;
        if !self.target.is_unset() {
            map.serialize_entry("target", &self.target)?;
        }
        if !self.object.is_unset() {
            map.serialize_entry("object", &self.object)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayRateLimitsClientGetResponse {
    pub fn builder() -> GatewayRateLimitsClientGetResponseBuilder {
        GatewayRateLimitsClientGetResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001303";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayRateLimitsClientGetResponseBuilder {
    id: Option<String>,
    name: Patch<String>,
    conditions: Optional<Vec<GatewayCondition>>,
    group_by: Optional<Vec<GatewayGroupBy>>,
    r#type: Option<String>,
    unit: Option<String>,
    value: Option<FiniteNumber>,
    status: Option<String>,
    workspace_id: Option<String>,
    organisation_id: Option<String>,
    created_at: Option<String>,
    last_updated_at: Option<String>,
    target: Optional<String>,
    object: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayRateLimitsClientGetResponseBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn conditions(mut self, value: Optional<Vec<GatewayCondition>>) -> Self {
        self.conditions = value;
        self
    }
    pub fn group_by(mut self, value: Optional<Vec<GatewayGroupBy>>) -> Self {
        self.group_by = value;
        self
    }
    pub fn r#type(mut self, value: String) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn unit(mut self, value: String) -> Self {
        self.unit = Some(value);
        self
    }
    pub fn value(mut self, value: FiniteNumber) -> Self {
        self.value = Some(value);
        self
    }
    pub fn status(mut self, value: String) -> Self {
        self.status = Some(value);
        self
    }
    pub fn workspace_id(mut self, value: String) -> Self {
        self.workspace_id = Some(value);
        self
    }
    pub fn organisation_id(mut self, value: String) -> Self {
        self.organisation_id = Some(value);
        self
    }
    pub fn created_at(mut self, value: String) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn last_updated_at(mut self, value: String) -> Self {
        self.last_updated_at = Some(value);
        self
    }
    pub fn target(mut self, value: Optional<String>) -> Self {
        self.target = value;
        self
    }
    pub fn object(mut self, value: Optional<String>) -> Self {
        self.object = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayRateLimitsClientGetResponse> {
        Ok(GatewayRateLimitsClientGetResponse {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self.name,
            conditions: self.conditions,
            group_by: self.group_by,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            unit: self
                .unit
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            value: self
                .value
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            workspace_id: self
                .workspace_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            organisation_id: self
                .organisation_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            last_updated_at: self
                .last_updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            target: self.target,
            object: self.object,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayRateLimitsClientGetResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayRateLimitsClientGetResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayRateLimitsClientGetResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRateLimitsClientGetResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayRateLimitsClientGetResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRateLimitsClientGetResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001240`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayRateLimitsClientListOptions {
    #[serde(rename = "workspace_id", default)]
    pub workspace_id: Optional<String>,
    #[serde(rename = "status", default)]
    pub status: Optional<String>,
    #[serde(rename = "type", default)]
    pub r#type: Optional<String>,
    #[serde(rename = "unit", default)]
    pub unit: Optional<String>,
    #[serde(rename = "target", default)]
    pub target: Optional<String>,
    #[serde(rename = "page_size", default)]
    pub page_size: Optional<FiniteNumber>,
    #[serde(rename = "current_page", default)]
    pub current_page: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayRateLimitsClientListOptions {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "workspace_id",
            "status",
            "type",
            "unit",
            "target",
            "page_size",
            "current_page",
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
        if !self.workspace_id.is_unset() {
            map.serialize_entry("workspace_id", &self.workspace_id)?;
        }
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        if !self.unit.is_unset() {
            map.serialize_entry("unit", &self.unit)?;
        }
        if !self.target.is_unset() {
            map.serialize_entry("target", &self.target)?;
        }
        if !self.page_size.is_unset() {
            map.serialize_entry("page_size", &self.page_size)?;
        }
        if !self.current_page.is_unset() {
            map.serialize_entry("current_page", &self.current_page)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayRateLimitsClientListOptions {
    pub fn builder() -> GatewayRateLimitsClientListOptionsBuilder {
        GatewayRateLimitsClientListOptionsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001240";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayRateLimitsClientListOptionsBuilder {
    workspace_id: Optional<String>,
    status: Optional<String>,
    r#type: Optional<String>,
    unit: Optional<String>,
    target: Optional<String>,
    page_size: Optional<FiniteNumber>,
    current_page: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayRateLimitsClientListOptionsBuilder {
    pub fn workspace_id(mut self, value: Optional<String>) -> Self {
        self.workspace_id = value;
        self
    }
    pub fn status(mut self, value: Optional<String>) -> Self {
        self.status = value;
        self
    }
    pub fn r#type(mut self, value: Optional<String>) -> Self {
        self.r#type = value;
        self
    }
    pub fn unit(mut self, value: Optional<String>) -> Self {
        self.unit = value;
        self
    }
    pub fn target(mut self, value: Optional<String>) -> Self {
        self.target = value;
        self
    }
    pub fn page_size(mut self, value: Optional<FiniteNumber>) -> Self {
        self.page_size = value;
        self
    }
    pub fn current_page(mut self, value: Optional<FiniteNumber>) -> Self {
        self.current_page = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayRateLimitsClientListOptions> {
        Ok(GatewayRateLimitsClientListOptions {
            workspace_id: self.workspace_id,
            status: self.status,
            r#type: self.r#type,
            unit: self.unit,
            target: self.target,
            page_size: self.page_size,
            current_page: self.current_page,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayRateLimitsClientListOptions> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayRateLimitsClientListOptions::parse(value, mode)
    }
}
impl fmt::Debug for GatewayRateLimitsClientListOptionsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRateLimitsClientListOptionsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayRateLimitsClientListOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRateLimitsClientListOptions([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001276`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayRateLimitsClientListResponse {
    #[serde(rename = "object", default)]
    pub object: Optional<String>,
    #[serde(rename = "data", default)]
    pub data: Optional<Vec<GatewayRateLimitsPolicy>>,
    #[serde(rename = "total", default)]
    pub total: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayRateLimitsClientListResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["object", "data", "total"];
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
        if !self.object.is_unset() {
            map.serialize_entry("object", &self.object)?;
        }
        if !self.data.is_unset() {
            map.serialize_entry("data", &self.data)?;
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
impl GatewayRateLimitsClientListResponse {
    pub fn builder() -> GatewayRateLimitsClientListResponseBuilder {
        GatewayRateLimitsClientListResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001276";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayRateLimitsClientListResponseBuilder {
    object: Optional<String>,
    data: Optional<Vec<GatewayRateLimitsPolicy>>,
    total: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayRateLimitsClientListResponseBuilder {
    pub fn object(mut self, value: Optional<String>) -> Self {
        self.object = value;
        self
    }
    pub fn data(mut self, value: Optional<Vec<GatewayRateLimitsPolicy>>) -> Self {
        self.data = value;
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
    pub fn build(self) -> crate::Result<GatewayRateLimitsClientListResponse> {
        Ok(GatewayRateLimitsClientListResponse {
            object: self.object,
            data: self.data,
            total: self.total,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayRateLimitsClientListResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayRateLimitsClientListResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayRateLimitsClientListResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRateLimitsClientListResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayRateLimitsClientListResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRateLimitsClientListResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001308`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayRateLimitsClientUpdateRequest {
    #[serde(rename = "name", default)]
    pub name: Optional<String>,
    #[serde(rename = "unit", default)]
    pub unit: Optional<String>,
    #[serde(rename = "value", default)]
    pub value: Optional<FiniteNumber>,
    #[serde(rename = "conditions", default)]
    pub conditions: Optional<Vec<GatewayRequestCondition>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayRateLimitsClientUpdateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "unit", "value", "conditions"];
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
        if !self.unit.is_unset() {
            map.serialize_entry("unit", &self.unit)?;
        }
        if !self.value.is_unset() {
            map.serialize_entry("value", &self.value)?;
        }
        if !self.conditions.is_unset() {
            map.serialize_entry("conditions", &self.conditions)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayRateLimitsClientUpdateRequest {
    pub fn builder() -> GatewayRateLimitsClientUpdateRequestBuilder {
        GatewayRateLimitsClientUpdateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001308";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayRateLimitsClientUpdateRequestBuilder {
    name: Optional<String>,
    unit: Optional<String>,
    value: Optional<FiniteNumber>,
    conditions: Optional<Vec<GatewayRequestCondition>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayRateLimitsClientUpdateRequestBuilder {
    pub fn name(mut self, value: Optional<String>) -> Self {
        self.name = value;
        self
    }
    pub fn unit(mut self, value: Optional<String>) -> Self {
        self.unit = value;
        self
    }
    pub fn value(mut self, value: Optional<FiniteNumber>) -> Self {
        self.value = value;
        self
    }
    pub fn conditions(mut self, value: Optional<Vec<GatewayRequestCondition>>) -> Self {
        self.conditions = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayRateLimitsClientUpdateRequest> {
        Ok(GatewayRateLimitsClientUpdateRequest {
            name: self.name,
            unit: self.unit,
            value: self.value,
            conditions: self.conditions,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayRateLimitsClientUpdateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayRateLimitsClientUpdateRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayRateLimitsClientUpdateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRateLimitsClientUpdateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayRateLimitsClientUpdateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRateLimitsClientUpdateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001318`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayRateLimitsClientUpdateResponse {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayRateLimitsClientUpdateResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayRateLimitsClientUpdateResponse {
    pub fn builder() -> GatewayRateLimitsClientUpdateResponseBuilder {
        GatewayRateLimitsClientUpdateResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001318";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayRateLimitsClientUpdateResponseBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayRateLimitsClientUpdateResponseBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayRateLimitsClientUpdateResponse> {
        Ok(GatewayRateLimitsClientUpdateResponse {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayRateLimitsClientUpdateResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayRateLimitsClientUpdateResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayRateLimitsClientUpdateResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRateLimitsClientUpdateResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayRateLimitsClientUpdateResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRateLimitsClientUpdateResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001256`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayRateLimitsPolicy {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "conditions", default)]
    pub conditions: Optional<Vec<GatewayCondition>>,
    #[serde(rename = "group_by", default)]
    pub group_by: Optional<Vec<GatewayGroupBy>>,
    #[serde(rename = "type")]
    pub r#type: String,
    #[serde(rename = "unit")]
    pub unit: String,
    #[serde(rename = "value")]
    pub value: FiniteNumber,
    #[serde(rename = "status")]
    pub status: String,
    #[serde(rename = "workspace_id")]
    pub workspace_id: String,
    #[serde(rename = "organisation_id")]
    pub organisation_id: String,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "last_updated_at")]
    pub last_updated_at: String,
    #[serde(rename = "target", default)]
    pub target: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayRateLimitsPolicy {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "name",
            "conditions",
            "group_by",
            "type",
            "unit",
            "value",
            "status",
            "workspace_id",
            "organisation_id",
            "created_at",
            "last_updated_at",
            "target",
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
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.conditions.is_unset() {
            map.serialize_entry("conditions", &self.conditions)?;
        }
        if !self.group_by.is_unset() {
            map.serialize_entry("group_by", &self.group_by)?;
        }
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("unit", &self.unit)?;
        map.serialize_entry("value", &self.value)?;
        map.serialize_entry("status", &self.status)?;
        map.serialize_entry("workspace_id", &self.workspace_id)?;
        map.serialize_entry("organisation_id", &self.organisation_id)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("last_updated_at", &self.last_updated_at)?;
        if !self.target.is_unset() {
            map.serialize_entry("target", &self.target)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayRateLimitsPolicy {
    pub fn builder() -> GatewayRateLimitsPolicyBuilder {
        GatewayRateLimitsPolicyBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001256";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayRateLimitsPolicyBuilder {
    id: Option<String>,
    name: Patch<String>,
    conditions: Optional<Vec<GatewayCondition>>,
    group_by: Optional<Vec<GatewayGroupBy>>,
    r#type: Option<String>,
    unit: Option<String>,
    value: Option<FiniteNumber>,
    status: Option<String>,
    workspace_id: Option<String>,
    organisation_id: Option<String>,
    created_at: Option<String>,
    last_updated_at: Option<String>,
    target: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayRateLimitsPolicyBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn conditions(mut self, value: Optional<Vec<GatewayCondition>>) -> Self {
        self.conditions = value;
        self
    }
    pub fn group_by(mut self, value: Optional<Vec<GatewayGroupBy>>) -> Self {
        self.group_by = value;
        self
    }
    pub fn r#type(mut self, value: String) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn unit(mut self, value: String) -> Self {
        self.unit = Some(value);
        self
    }
    pub fn value(mut self, value: FiniteNumber) -> Self {
        self.value = Some(value);
        self
    }
    pub fn status(mut self, value: String) -> Self {
        self.status = Some(value);
        self
    }
    pub fn workspace_id(mut self, value: String) -> Self {
        self.workspace_id = Some(value);
        self
    }
    pub fn organisation_id(mut self, value: String) -> Self {
        self.organisation_id = Some(value);
        self
    }
    pub fn created_at(mut self, value: String) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn last_updated_at(mut self, value: String) -> Self {
        self.last_updated_at = Some(value);
        self
    }
    pub fn target(mut self, value: Optional<String>) -> Self {
        self.target = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayRateLimitsPolicy> {
        Ok(GatewayRateLimitsPolicy {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self.name,
            conditions: self.conditions,
            group_by: self.group_by,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            unit: self
                .unit
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            value: self
                .value
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            workspace_id: self
                .workspace_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            organisation_id: self
                .organisation_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            last_updated_at: self
                .last_updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            target: self.target,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayRateLimitsPolicy> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayRateLimitsPolicy::parse(value, mode)
    }
}
impl fmt::Debug for GatewayRateLimitsPolicyBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRateLimitsPolicyBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayRateLimitsPolicy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRateLimitsPolicy([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006113`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayRealtimeConnectRequest {
    #[serde(rename = "model", default)]
    pub model: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<OpenValue<String>>,
}
impl Serialize for GatewayRealtimeConnectRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["model"];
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
        if !self.model.is_unset() {
            map.serialize_entry("model", &self.model)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayRealtimeConnectRequest {
    pub fn builder() -> GatewayRealtimeConnectRequestBuilder {
        GatewayRealtimeConnectRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006113";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayRealtimeConnectRequestBuilder {
    model: Optional<String>,
    extensions: Extensions<OpenValue<String>>,
}
impl GatewayRealtimeConnectRequestBuilder {
    pub fn model(mut self, value: Optional<String>) -> Self {
        self.model = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: OpenValue<String>) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayRealtimeConnectRequest> {
        Ok(GatewayRealtimeConnectRequest {
            model: self.model,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayRealtimeConnectRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayRealtimeConnectRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayRealtimeConnectRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRealtimeConnectRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayRealtimeConnectRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRealtimeConnectRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006118`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayRealtimeEvent {
    #[serde(rename = "type")]
    pub r#type: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayRealtimeEvent {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type"];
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
        map.serialize_entry("type", &self.r#type)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayRealtimeEvent {
    pub fn builder() -> GatewayRealtimeEventBuilder {
        GatewayRealtimeEventBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006118";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayRealtimeEventBuilder {
    r#type: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayRealtimeEventBuilder {
    pub fn r#type(mut self, value: String) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayRealtimeEvent> {
        Ok(GatewayRealtimeEvent {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayRealtimeEvent> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayRealtimeEvent::parse(value, mode)
    }
}
impl fmt::Debug for GatewayRealtimeEventBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRealtimeEventBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayRealtimeEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRealtimeEvent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000242`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayRegexMatchParameters {
    #[serde(rename = "rule")]
    pub rule: String,
    #[serde(rename = "not", default)]
    pub not: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayRegexMatchParameters {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["rule", "not"];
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
        map.serialize_entry("rule", &self.rule)?;
        if !self.not.is_unset() {
            map.serialize_entry("not", &self.not)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayRegexMatchParameters {
    pub fn builder() -> GatewayRegexMatchParametersBuilder {
        GatewayRegexMatchParametersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000242";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayRegexMatchParametersBuilder {
    rule: Option<String>,
    not: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayRegexMatchParametersBuilder {
    pub fn rule(mut self, value: String) -> Self {
        self.rule = Some(value);
        self
    }
    pub fn not(mut self, value: Optional<bool>) -> Self {
        self.not = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayRegexMatchParameters> {
        Ok(GatewayRegexMatchParameters {
            rule: self
                .rule
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            not: self.not,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayRegexMatchParameters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayRegexMatchParameters::parse(value, mode)
    }
}
impl fmt::Debug for GatewayRegexMatchParametersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRegexMatchParametersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayRegexMatchParameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRegexMatchParameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001558`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayRequestAwsAccessKeyAuthConfig {
    #[serde(rename = "aws_auth_type")]
    pub aws_auth_type: GatewayRequestAwsAccessKeyAuthConfigAwsAuthType,
    #[serde(rename = "aws_access_key_id")]
    pub aws_access_key_id: String,
    #[serde(rename = "aws_secret_access_key")]
    pub aws_secret_access_key: String,
    #[serde(rename = "aws_region")]
    pub aws_region: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayRequestAwsAccessKeyAuthConfig {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "aws_auth_type",
            "aws_access_key_id",
            "aws_secret_access_key",
            "aws_region",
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
        map.serialize_entry("aws_auth_type", &self.aws_auth_type)?;
        map.serialize_entry("aws_access_key_id", &self.aws_access_key_id)?;
        map.serialize_entry("aws_secret_access_key", &self.aws_secret_access_key)?;
        map.serialize_entry("aws_region", &self.aws_region)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayRequestAwsAccessKeyAuthConfig {
    pub fn builder() -> GatewayRequestAwsAccessKeyAuthConfigBuilder {
        GatewayRequestAwsAccessKeyAuthConfigBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001558";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayRequestAwsAccessKeyAuthConfigBuilder {
    aws_auth_type: Option<GatewayRequestAwsAccessKeyAuthConfigAwsAuthType>,
    aws_access_key_id: Option<String>,
    aws_secret_access_key: Option<String>,
    aws_region: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayRequestAwsAccessKeyAuthConfigBuilder {
    pub fn aws_auth_type(mut self, value: GatewayRequestAwsAccessKeyAuthConfigAwsAuthType) -> Self {
        self.aws_auth_type = Some(value);
        self
    }
    pub fn aws_access_key_id(mut self, value: String) -> Self {
        self.aws_access_key_id = Some(value);
        self
    }
    pub fn aws_secret_access_key(mut self, value: String) -> Self {
        self.aws_secret_access_key = Some(value);
        self
    }
    pub fn aws_region(mut self, value: String) -> Self {
        self.aws_region = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayRequestAwsAccessKeyAuthConfig> {
        Ok(GatewayRequestAwsAccessKeyAuthConfig {
            aws_auth_type: self
                .aws_auth_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            aws_access_key_id: self
                .aws_access_key_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            aws_secret_access_key: self
                .aws_secret_access_key
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            aws_region: self
                .aws_region
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayRequestAwsAccessKeyAuthConfig> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayRequestAwsAccessKeyAuthConfig::parse(value, mode)
    }
}
impl fmt::Debug for GatewayRequestAwsAccessKeyAuthConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestAwsAccessKeyAuthConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayRequestAwsAccessKeyAuthConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestAwsAccessKeyAuthConfig([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001560`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayRequestAwsAccessKeyAuthConfigAwsAuthType {
    AccessKey,
}
impl GatewayRequestAwsAccessKeyAuthConfigAwsAuthType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::AccessKey => "accessKey",
        }
    }
}
impl Serialize for GatewayRequestAwsAccessKeyAuthConfigAwsAuthType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayRequestAwsAccessKeyAuthConfigAwsAuthType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "accessKey" => Ok(Self::AccessKey),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayRequestAwsAccessKeyAuthConfigAwsAuthType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestAwsAccessKeyAuthConfigAwsAuthType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001564`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayRequestAwsAssumedRoleAuthConfig {
    #[serde(rename = "aws_auth_type")]
    pub aws_auth_type: GatewayRequestAwsAssumedRoleAuthConfigAwsAuthType,
    #[serde(rename = "aws_role_arn")]
    pub aws_role_arn: String,
    #[serde(rename = "aws_external_id", default)]
    pub aws_external_id: Patch<String>,
    #[serde(rename = "aws_region")]
    pub aws_region: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayRequestAwsAssumedRoleAuthConfig {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "aws_auth_type",
            "aws_role_arn",
            "aws_external_id",
            "aws_region",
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
        map.serialize_entry("aws_auth_type", &self.aws_auth_type)?;
        map.serialize_entry("aws_role_arn", &self.aws_role_arn)?;
        if !self.aws_external_id.is_unset() {
            map.serialize_entry("aws_external_id", &self.aws_external_id)?;
        }
        map.serialize_entry("aws_region", &self.aws_region)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayRequestAwsAssumedRoleAuthConfig {
    pub fn builder() -> GatewayRequestAwsAssumedRoleAuthConfigBuilder {
        GatewayRequestAwsAssumedRoleAuthConfigBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001564";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayRequestAwsAssumedRoleAuthConfigBuilder {
    aws_auth_type: Option<GatewayRequestAwsAssumedRoleAuthConfigAwsAuthType>,
    aws_role_arn: Option<String>,
    aws_external_id: Patch<String>,
    aws_region: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayRequestAwsAssumedRoleAuthConfigBuilder {
    pub fn aws_auth_type(
        mut self,
        value: GatewayRequestAwsAssumedRoleAuthConfigAwsAuthType,
    ) -> Self {
        self.aws_auth_type = Some(value);
        self
    }
    pub fn aws_role_arn(mut self, value: String) -> Self {
        self.aws_role_arn = Some(value);
        self
    }
    pub fn aws_external_id(mut self, value: Patch<String>) -> Self {
        self.aws_external_id = value;
        self
    }
    pub fn aws_region(mut self, value: String) -> Self {
        self.aws_region = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayRequestAwsAssumedRoleAuthConfig> {
        Ok(GatewayRequestAwsAssumedRoleAuthConfig {
            aws_auth_type: self
                .aws_auth_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            aws_role_arn: self
                .aws_role_arn
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            aws_external_id: self.aws_external_id,
            aws_region: self
                .aws_region
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayRequestAwsAssumedRoleAuthConfig> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayRequestAwsAssumedRoleAuthConfig::parse(value, mode)
    }
}
impl fmt::Debug for GatewayRequestAwsAssumedRoleAuthConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestAwsAssumedRoleAuthConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayRequestAwsAssumedRoleAuthConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestAwsAssumedRoleAuthConfig([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001566`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayRequestAwsAssumedRoleAuthConfigAwsAuthType {
    AssumedRole,
}
impl GatewayRequestAwsAssumedRoleAuthConfigAwsAuthType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::AssumedRole => "assumedRole",
        }
    }
}
impl Serialize for GatewayRequestAwsAssumedRoleAuthConfigAwsAuthType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayRequestAwsAssumedRoleAuthConfigAwsAuthType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "assumedRole" => Ok(Self::AssumedRole),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayRequestAwsAssumedRoleAuthConfigAwsAuthType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestAwsAssumedRoleAuthConfigAwsAuthType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001572`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayRequestAwsServiceRoleAuthConfig {
    #[serde(rename = "aws_auth_type")]
    pub aws_auth_type: GatewayRequestAwsServiceRoleAuthConfigAwsAuthType,
    #[serde(rename = "aws_region", default)]
    pub aws_region: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayRequestAwsServiceRoleAuthConfig {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["aws_auth_type", "aws_region"];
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
        map.serialize_entry("aws_auth_type", &self.aws_auth_type)?;
        if !self.aws_region.is_unset() {
            map.serialize_entry("aws_region", &self.aws_region)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayRequestAwsServiceRoleAuthConfig {
    pub fn builder() -> GatewayRequestAwsServiceRoleAuthConfigBuilder {
        GatewayRequestAwsServiceRoleAuthConfigBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001572";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayRequestAwsServiceRoleAuthConfigBuilder {
    aws_auth_type: Option<GatewayRequestAwsServiceRoleAuthConfigAwsAuthType>,
    aws_region: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayRequestAwsServiceRoleAuthConfigBuilder {
    pub fn aws_auth_type(
        mut self,
        value: GatewayRequestAwsServiceRoleAuthConfigAwsAuthType,
    ) -> Self {
        self.aws_auth_type = Some(value);
        self
    }
    pub fn aws_region(mut self, value: Optional<String>) -> Self {
        self.aws_region = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayRequestAwsServiceRoleAuthConfig> {
        Ok(GatewayRequestAwsServiceRoleAuthConfig {
            aws_auth_type: self
                .aws_auth_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            aws_region: self.aws_region,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayRequestAwsServiceRoleAuthConfig> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayRequestAwsServiceRoleAuthConfig::parse(value, mode)
    }
}
impl fmt::Debug for GatewayRequestAwsServiceRoleAuthConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestAwsServiceRoleAuthConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayRequestAwsServiceRoleAuthConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestAwsServiceRoleAuthConfig([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001574`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayRequestAwsServiceRoleAuthConfigAwsAuthType {
    ServiceRole,
}
impl GatewayRequestAwsServiceRoleAuthConfigAwsAuthType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ServiceRole => "serviceRole",
        }
    }
}
impl Serialize for GatewayRequestAwsServiceRoleAuthConfigAwsAuthType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayRequestAwsServiceRoleAuthConfigAwsAuthType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "serviceRole" => Ok(Self::ServiceRole),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayRequestAwsServiceRoleAuthConfigAwsAuthType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestAwsServiceRoleAuthConfigAwsAuthType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001590`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayRequestAzureDefaultAuthConfig {
    #[serde(rename = "azure_auth_mode")]
    pub azure_auth_mode: GatewayRequestAzureDefaultAuthConfigAzureAuthMode,
    #[serde(rename = "azure_vault_url")]
    pub azure_vault_url: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayRequestAzureDefaultAuthConfig {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["azure_auth_mode", "azure_vault_url"];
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
        map.serialize_entry("azure_auth_mode", &self.azure_auth_mode)?;
        map.serialize_entry("azure_vault_url", &self.azure_vault_url)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayRequestAzureDefaultAuthConfig {
    pub fn builder() -> GatewayRequestAzureDefaultAuthConfigBuilder {
        GatewayRequestAzureDefaultAuthConfigBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001590";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayRequestAzureDefaultAuthConfigBuilder {
    azure_auth_mode: Option<GatewayRequestAzureDefaultAuthConfigAzureAuthMode>,
    azure_vault_url: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayRequestAzureDefaultAuthConfigBuilder {
    pub fn azure_auth_mode(
        mut self,
        value: GatewayRequestAzureDefaultAuthConfigAzureAuthMode,
    ) -> Self {
        self.azure_auth_mode = Some(value);
        self
    }
    pub fn azure_vault_url(mut self, value: String) -> Self {
        self.azure_vault_url = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayRequestAzureDefaultAuthConfig> {
        Ok(GatewayRequestAzureDefaultAuthConfig {
            azure_auth_mode: self
                .azure_auth_mode
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            azure_vault_url: self
                .azure_vault_url
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayRequestAzureDefaultAuthConfig> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayRequestAzureDefaultAuthConfig::parse(value, mode)
    }
}
impl fmt::Debug for GatewayRequestAzureDefaultAuthConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestAzureDefaultAuthConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayRequestAzureDefaultAuthConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestAzureDefaultAuthConfig([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001592`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayRequestAzureDefaultAuthConfigAzureAuthMode {
    Default,
}
impl GatewayRequestAzureDefaultAuthConfigAzureAuthMode {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Default => "default",
        }
    }
}
impl Serialize for GatewayRequestAzureDefaultAuthConfigAzureAuthMode {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayRequestAzureDefaultAuthConfigAzureAuthMode {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "default" => Ok(Self::Default),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayRequestAzureDefaultAuthConfigAzureAuthMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestAzureDefaultAuthConfigAzureAuthMode([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001577`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayRequestAzureEntraAuthConfig {
    #[serde(rename = "azure_auth_mode")]
    pub azure_auth_mode: GatewayRequestAzureEntraAuthConfigAzureAuthMode,
    #[serde(rename = "azure_entra_tenant_id")]
    pub azure_entra_tenant_id: String,
    #[serde(rename = "azure_entra_client_id")]
    pub azure_entra_client_id: String,
    #[serde(rename = "azure_entra_client_secret")]
    pub azure_entra_client_secret: String,
    #[serde(rename = "azure_vault_url")]
    pub azure_vault_url: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayRequestAzureEntraAuthConfig {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "azure_auth_mode",
            "azure_entra_tenant_id",
            "azure_entra_client_id",
            "azure_entra_client_secret",
            "azure_vault_url",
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
        map.serialize_entry("azure_auth_mode", &self.azure_auth_mode)?;
        map.serialize_entry("azure_entra_tenant_id", &self.azure_entra_tenant_id)?;
        map.serialize_entry("azure_entra_client_id", &self.azure_entra_client_id)?;
        map.serialize_entry("azure_entra_client_secret", &self.azure_entra_client_secret)?;
        map.serialize_entry("azure_vault_url", &self.azure_vault_url)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayRequestAzureEntraAuthConfig {
    pub fn builder() -> GatewayRequestAzureEntraAuthConfigBuilder {
        GatewayRequestAzureEntraAuthConfigBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001577";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayRequestAzureEntraAuthConfigBuilder {
    azure_auth_mode: Option<GatewayRequestAzureEntraAuthConfigAzureAuthMode>,
    azure_entra_tenant_id: Option<String>,
    azure_entra_client_id: Option<String>,
    azure_entra_client_secret: Option<String>,
    azure_vault_url: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayRequestAzureEntraAuthConfigBuilder {
    pub fn azure_auth_mode(
        mut self,
        value: GatewayRequestAzureEntraAuthConfigAzureAuthMode,
    ) -> Self {
        self.azure_auth_mode = Some(value);
        self
    }
    pub fn azure_entra_tenant_id(mut self, value: String) -> Self {
        self.azure_entra_tenant_id = Some(value);
        self
    }
    pub fn azure_entra_client_id(mut self, value: String) -> Self {
        self.azure_entra_client_id = Some(value);
        self
    }
    pub fn azure_entra_client_secret(mut self, value: String) -> Self {
        self.azure_entra_client_secret = Some(value);
        self
    }
    pub fn azure_vault_url(mut self, value: String) -> Self {
        self.azure_vault_url = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayRequestAzureEntraAuthConfig> {
        Ok(GatewayRequestAzureEntraAuthConfig {
            azure_auth_mode: self
                .azure_auth_mode
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            azure_entra_tenant_id: self
                .azure_entra_tenant_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            azure_entra_client_id: self
                .azure_entra_client_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            azure_entra_client_secret: self
                .azure_entra_client_secret
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            azure_vault_url: self
                .azure_vault_url
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayRequestAzureEntraAuthConfig> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayRequestAzureEntraAuthConfig::parse(value, mode)
    }
}
impl fmt::Debug for GatewayRequestAzureEntraAuthConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestAzureEntraAuthConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayRequestAzureEntraAuthConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestAzureEntraAuthConfig([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001579`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayRequestAzureEntraAuthConfigAzureAuthMode {
    Entra,
}
impl GatewayRequestAzureEntraAuthConfigAzureAuthMode {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Entra => "entra",
        }
    }
}
impl Serialize for GatewayRequestAzureEntraAuthConfigAzureAuthMode {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayRequestAzureEntraAuthConfigAzureAuthMode {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "entra" => Ok(Self::Entra),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayRequestAzureEntraAuthConfigAzureAuthMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestAzureEntraAuthConfigAzureAuthMode([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001584`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayRequestAzureManagedAuthConfig {
    #[serde(rename = "azure_auth_mode")]
    pub azure_auth_mode: GatewayRequestAzureManagedAuthConfigAzureAuthMode,
    #[serde(rename = "azure_managed_client_id", default)]
    pub azure_managed_client_id: Optional<String>,
    #[serde(rename = "azure_vault_url")]
    pub azure_vault_url: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayRequestAzureManagedAuthConfig {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "azure_auth_mode",
            "azure_managed_client_id",
            "azure_vault_url",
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
        map.serialize_entry("azure_auth_mode", &self.azure_auth_mode)?;
        if !self.azure_managed_client_id.is_unset() {
            map.serialize_entry("azure_managed_client_id", &self.azure_managed_client_id)?;
        }
        map.serialize_entry("azure_vault_url", &self.azure_vault_url)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayRequestAzureManagedAuthConfig {
    pub fn builder() -> GatewayRequestAzureManagedAuthConfigBuilder {
        GatewayRequestAzureManagedAuthConfigBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001584";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayRequestAzureManagedAuthConfigBuilder {
    azure_auth_mode: Option<GatewayRequestAzureManagedAuthConfigAzureAuthMode>,
    azure_managed_client_id: Optional<String>,
    azure_vault_url: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayRequestAzureManagedAuthConfigBuilder {
    pub fn azure_auth_mode(
        mut self,
        value: GatewayRequestAzureManagedAuthConfigAzureAuthMode,
    ) -> Self {
        self.azure_auth_mode = Some(value);
        self
    }
    pub fn azure_managed_client_id(mut self, value: Optional<String>) -> Self {
        self.azure_managed_client_id = value;
        self
    }
    pub fn azure_vault_url(mut self, value: String) -> Self {
        self.azure_vault_url = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayRequestAzureManagedAuthConfig> {
        Ok(GatewayRequestAzureManagedAuthConfig {
            azure_auth_mode: self
                .azure_auth_mode
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            azure_managed_client_id: self.azure_managed_client_id,
            azure_vault_url: self
                .azure_vault_url
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayRequestAzureManagedAuthConfig> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayRequestAzureManagedAuthConfig::parse(value, mode)
    }
}
impl fmt::Debug for GatewayRequestAzureManagedAuthConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestAzureManagedAuthConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayRequestAzureManagedAuthConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestAzureManagedAuthConfig([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001586`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayRequestAzureManagedAuthConfigAzureAuthMode {
    Managed,
}
impl GatewayRequestAzureManagedAuthConfigAzureAuthMode {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Managed => "managed",
        }
    }
}
impl Serialize for GatewayRequestAzureManagedAuthConfigAzureAuthMode {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayRequestAzureManagedAuthConfigAzureAuthMode {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "managed" => Ok(Self::Managed),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayRequestAzureManagedAuthConfigAzureAuthMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestAzureManagedAuthConfigAzureAuthMode([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001133`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayRequestCondition {
    #[serde(rename = "key")]
    pub key: String,
    #[serde(rename = "value")]
    pub value: GatewayRequestConditionValue,
    #[serde(rename = "excludes", default)]
    pub excludes: Optional<GatewayRequestConditionExcludes>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayRequestCondition {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["key", "value", "excludes"];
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
        map.serialize_entry("value", &self.value)?;
        if !self.excludes.is_unset() {
            map.serialize_entry("excludes", &self.excludes)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayRequestCondition {
    pub fn builder() -> GatewayRequestConditionBuilder {
        GatewayRequestConditionBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001133";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayRequestConditionBuilder {
    key: Option<String>,
    value: Option<GatewayRequestConditionValue>,
    excludes: Optional<GatewayRequestConditionExcludes>,
    extensions: Extensions<JsonValue>,
}
impl GatewayRequestConditionBuilder {
    pub fn key(mut self, value: String) -> Self {
        self.key = Some(value);
        self
    }
    pub fn value(mut self, value: GatewayRequestConditionValue) -> Self {
        self.value = Some(value);
        self
    }
    pub fn excludes(mut self, value: Optional<GatewayRequestConditionExcludes>) -> Self {
        self.excludes = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayRequestCondition> {
        Ok(GatewayRequestCondition {
            key: self
                .key
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            value: self
                .value
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            excludes: self.excludes,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayRequestCondition> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayRequestCondition::parse(value, mode)
    }
}
impl fmt::Debug for GatewayRequestConditionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestConditionBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayRequestCondition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestCondition([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001141`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayRequestConditionExcludes {
    Variant1(String),
    Variant2(Vec<String>),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayRequestConditionExcludes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestConditionExcludes([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001136`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayRequestConditionValue {
    Variant1(String),
    Variant2(Vec<String>),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayRequestConditionValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestConditionValue([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001145`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayRequestGroupBy {
    #[serde(rename = "key")]
    pub key: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayRequestGroupBy {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["key"];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayRequestGroupBy {
    pub fn builder() -> GatewayRequestGroupByBuilder {
        GatewayRequestGroupByBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001145";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayRequestGroupByBuilder {
    key: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayRequestGroupByBuilder {
    pub fn key(mut self, value: String) -> Self {
        self.key = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayRequestGroupBy> {
        Ok(GatewayRequestGroupBy {
            key: self
                .key
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayRequestGroupBy> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayRequestGroupBy::parse(value, mode)
    }
}
impl fmt::Debug for GatewayRequestGroupByBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestGroupByBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayRequestGroupBy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestGroupBy([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001601`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayRequestHashicorpAppRoleAuthConfig {
    #[serde(rename = "vault_auth_type")]
    pub vault_auth_type: GatewayRequestHashicorpAppRoleAuthConfigVaultAuthType,
    #[serde(rename = "vault_addr")]
    pub vault_addr: String,
    #[serde(rename = "vault_role_id")]
    pub vault_role_id: String,
    #[serde(rename = "vault_secret_id")]
    pub vault_secret_id: String,
    #[serde(rename = "vault_namespace", default)]
    pub vault_namespace: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayRequestHashicorpAppRoleAuthConfig {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "vault_auth_type",
            "vault_addr",
            "vault_role_id",
            "vault_secret_id",
            "vault_namespace",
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
        map.serialize_entry("vault_auth_type", &self.vault_auth_type)?;
        map.serialize_entry("vault_addr", &self.vault_addr)?;
        map.serialize_entry("vault_role_id", &self.vault_role_id)?;
        map.serialize_entry("vault_secret_id", &self.vault_secret_id)?;
        if !self.vault_namespace.is_unset() {
            map.serialize_entry("vault_namespace", &self.vault_namespace)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayRequestHashicorpAppRoleAuthConfig {
    pub fn builder() -> GatewayRequestHashicorpAppRoleAuthConfigBuilder {
        GatewayRequestHashicorpAppRoleAuthConfigBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001601";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayRequestHashicorpAppRoleAuthConfigBuilder {
    vault_auth_type: Option<GatewayRequestHashicorpAppRoleAuthConfigVaultAuthType>,
    vault_addr: Option<String>,
    vault_role_id: Option<String>,
    vault_secret_id: Option<String>,
    vault_namespace: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayRequestHashicorpAppRoleAuthConfigBuilder {
    pub fn vault_auth_type(
        mut self,
        value: GatewayRequestHashicorpAppRoleAuthConfigVaultAuthType,
    ) -> Self {
        self.vault_auth_type = Some(value);
        self
    }
    pub fn vault_addr(mut self, value: String) -> Self {
        self.vault_addr = Some(value);
        self
    }
    pub fn vault_role_id(mut self, value: String) -> Self {
        self.vault_role_id = Some(value);
        self
    }
    pub fn vault_secret_id(mut self, value: String) -> Self {
        self.vault_secret_id = Some(value);
        self
    }
    pub fn vault_namespace(mut self, value: Optional<String>) -> Self {
        self.vault_namespace = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayRequestHashicorpAppRoleAuthConfig> {
        Ok(GatewayRequestHashicorpAppRoleAuthConfig {
            vault_auth_type: self
                .vault_auth_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            vault_addr: self
                .vault_addr
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            vault_role_id: self
                .vault_role_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            vault_secret_id: self
                .vault_secret_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            vault_namespace: self.vault_namespace,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayRequestHashicorpAppRoleAuthConfig> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayRequestHashicorpAppRoleAuthConfig::parse(value, mode)
    }
}
impl fmt::Debug for GatewayRequestHashicorpAppRoleAuthConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestHashicorpAppRoleAuthConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayRequestHashicorpAppRoleAuthConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestHashicorpAppRoleAuthConfig([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001603`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayRequestHashicorpAppRoleAuthConfigVaultAuthType {
    Approle,
}
impl GatewayRequestHashicorpAppRoleAuthConfigVaultAuthType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Approle => "approle",
        }
    }
}
impl Serialize for GatewayRequestHashicorpAppRoleAuthConfigVaultAuthType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayRequestHashicorpAppRoleAuthConfigVaultAuthType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "approle" => Ok(Self::Approle),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayRequestHashicorpAppRoleAuthConfigVaultAuthType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestHashicorpAppRoleAuthConfigVaultAuthType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001609`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayRequestHashicorpKubernetesAuthConfig {
    #[serde(rename = "vault_auth_type")]
    pub vault_auth_type: GatewayRequestHashicorpKubernetesAuthConfigVaultAuthType,
    #[serde(rename = "vault_addr")]
    pub vault_addr: String,
    #[serde(rename = "vault_role")]
    pub vault_role: String,
    #[serde(rename = "vault_namespace", default)]
    pub vault_namespace: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayRequestHashicorpKubernetesAuthConfig {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "vault_auth_type",
            "vault_addr",
            "vault_role",
            "vault_namespace",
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
        map.serialize_entry("vault_auth_type", &self.vault_auth_type)?;
        map.serialize_entry("vault_addr", &self.vault_addr)?;
        map.serialize_entry("vault_role", &self.vault_role)?;
        if !self.vault_namespace.is_unset() {
            map.serialize_entry("vault_namespace", &self.vault_namespace)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayRequestHashicorpKubernetesAuthConfig {
    pub fn builder() -> GatewayRequestHashicorpKubernetesAuthConfigBuilder {
        GatewayRequestHashicorpKubernetesAuthConfigBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001609";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayRequestHashicorpKubernetesAuthConfigBuilder {
    vault_auth_type: Option<GatewayRequestHashicorpKubernetesAuthConfigVaultAuthType>,
    vault_addr: Option<String>,
    vault_role: Option<String>,
    vault_namespace: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayRequestHashicorpKubernetesAuthConfigBuilder {
    pub fn vault_auth_type(
        mut self,
        value: GatewayRequestHashicorpKubernetesAuthConfigVaultAuthType,
    ) -> Self {
        self.vault_auth_type = Some(value);
        self
    }
    pub fn vault_addr(mut self, value: String) -> Self {
        self.vault_addr = Some(value);
        self
    }
    pub fn vault_role(mut self, value: String) -> Self {
        self.vault_role = Some(value);
        self
    }
    pub fn vault_namespace(mut self, value: Optional<String>) -> Self {
        self.vault_namespace = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayRequestHashicorpKubernetesAuthConfig> {
        Ok(GatewayRequestHashicorpKubernetesAuthConfig {
            vault_auth_type: self
                .vault_auth_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            vault_addr: self
                .vault_addr
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            vault_role: self
                .vault_role
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            vault_namespace: self.vault_namespace,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayRequestHashicorpKubernetesAuthConfig> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayRequestHashicorpKubernetesAuthConfig::parse(value, mode)
    }
}
impl fmt::Debug for GatewayRequestHashicorpKubernetesAuthConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestHashicorpKubernetesAuthConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayRequestHashicorpKubernetesAuthConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestHashicorpKubernetesAuthConfig([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001611`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayRequestHashicorpKubernetesAuthConfigVaultAuthType {
    Kubernetes,
}
impl GatewayRequestHashicorpKubernetesAuthConfigVaultAuthType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Kubernetes => "kubernetes",
        }
    }
}
impl Serialize for GatewayRequestHashicorpKubernetesAuthConfigVaultAuthType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayRequestHashicorpKubernetesAuthConfigVaultAuthType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "kubernetes" => Ok(Self::Kubernetes),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayRequestHashicorpKubernetesAuthConfigVaultAuthType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestHashicorpKubernetesAuthConfigVaultAuthType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001594`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayRequestHashicorpTokenAuthConfig {
    #[serde(rename = "vault_auth_type")]
    pub vault_auth_type: GatewayRequestHashicorpTokenAuthConfigVaultAuthType,
    #[serde(rename = "vault_addr")]
    pub vault_addr: String,
    #[serde(rename = "vault_token")]
    pub vault_token: String,
    #[serde(rename = "vault_namespace", default)]
    pub vault_namespace: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayRequestHashicorpTokenAuthConfig {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "vault_auth_type",
            "vault_addr",
            "vault_token",
            "vault_namespace",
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
        map.serialize_entry("vault_auth_type", &self.vault_auth_type)?;
        map.serialize_entry("vault_addr", &self.vault_addr)?;
        map.serialize_entry("vault_token", &self.vault_token)?;
        if !self.vault_namespace.is_unset() {
            map.serialize_entry("vault_namespace", &self.vault_namespace)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayRequestHashicorpTokenAuthConfig {
    pub fn builder() -> GatewayRequestHashicorpTokenAuthConfigBuilder {
        GatewayRequestHashicorpTokenAuthConfigBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001594";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayRequestHashicorpTokenAuthConfigBuilder {
    vault_auth_type: Option<GatewayRequestHashicorpTokenAuthConfigVaultAuthType>,
    vault_addr: Option<String>,
    vault_token: Option<String>,
    vault_namespace: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayRequestHashicorpTokenAuthConfigBuilder {
    pub fn vault_auth_type(
        mut self,
        value: GatewayRequestHashicorpTokenAuthConfigVaultAuthType,
    ) -> Self {
        self.vault_auth_type = Some(value);
        self
    }
    pub fn vault_addr(mut self, value: String) -> Self {
        self.vault_addr = Some(value);
        self
    }
    pub fn vault_token(mut self, value: String) -> Self {
        self.vault_token = Some(value);
        self
    }
    pub fn vault_namespace(mut self, value: Optional<String>) -> Self {
        self.vault_namespace = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayRequestHashicorpTokenAuthConfig> {
        Ok(GatewayRequestHashicorpTokenAuthConfig {
            vault_auth_type: self
                .vault_auth_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            vault_addr: self
                .vault_addr
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            vault_token: self
                .vault_token
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            vault_namespace: self.vault_namespace,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayRequestHashicorpTokenAuthConfig> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayRequestHashicorpTokenAuthConfig::parse(value, mode)
    }
}
impl fmt::Debug for GatewayRequestHashicorpTokenAuthConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestHashicorpTokenAuthConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayRequestHashicorpTokenAuthConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestHashicorpTokenAuthConfig([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001596`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayRequestHashicorpTokenAuthConfigVaultAuthType {
    Token,
}
impl GatewayRequestHashicorpTokenAuthConfigVaultAuthType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Token => "token",
        }
    }
}
impl Serialize for GatewayRequestHashicorpTokenAuthConfigVaultAuthType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayRequestHashicorpTokenAuthConfigVaultAuthType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "token" => Ok(Self::Token),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayRequestHashicorpTokenAuthConfigVaultAuthType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestHashicorpTokenAuthConfigVaultAuthType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001399`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayRequestLogExportsRequestedData(Sequence<String>);
impl GatewayRequestLogExportsRequestedData {
    pub fn new(value: Sequence<String>) -> Self {
        Self(value)
    }
    pub fn as_inner(&self) -> &Sequence<String> {
        &self.0
    }
    pub fn into_inner(self) -> Sequence<String> {
        self.0
    }
}
impl fmt::Debug for GatewayRequestLogExportsRequestedData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestLogExportsRequestedData([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002073`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayRequestPayAsYouGoPricing {
    #[serde(rename = "request_token", default)]
    pub request_token: Optional<GatewayRequestTokenPricing>,
    #[serde(rename = "response_token", default)]
    pub response_token: Optional<GatewayRequestTokenPricing>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayRequestPayAsYouGoPricing {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["request_token", "response_token"];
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
        if !self.request_token.is_unset() {
            map.serialize_entry("request_token", &self.request_token)?;
        }
        if !self.response_token.is_unset() {
            map.serialize_entry("response_token", &self.response_token)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayRequestPayAsYouGoPricing {
    pub fn builder() -> GatewayRequestPayAsYouGoPricingBuilder {
        GatewayRequestPayAsYouGoPricingBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002073";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayRequestPayAsYouGoPricingBuilder {
    request_token: Optional<GatewayRequestTokenPricing>,
    response_token: Optional<GatewayRequestTokenPricing>,
    extensions: Extensions<JsonValue>,
}
impl GatewayRequestPayAsYouGoPricingBuilder {
    pub fn request_token(mut self, value: Optional<GatewayRequestTokenPricing>) -> Self {
        self.request_token = value;
        self
    }
    pub fn response_token(mut self, value: Optional<GatewayRequestTokenPricing>) -> Self {
        self.response_token = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayRequestPayAsYouGoPricing> {
        Ok(GatewayRequestPayAsYouGoPricing {
            request_token: self.request_token,
            response_token: self.response_token,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayRequestPayAsYouGoPricing> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayRequestPayAsYouGoPricing::parse(value, mode)
    }
}
impl fmt::Debug for GatewayRequestPayAsYouGoPricingBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestPayAsYouGoPricingBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayRequestPayAsYouGoPricing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestPayAsYouGoPricing([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001994`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayRequestPricingMultiplier {
    #[serde(rename = "default", default)]
    pub default: Patch<FiniteNumber>,
    #[serde(rename = "request_token", default)]
    pub request_token: Patch<FiniteNumber>,
    #[serde(rename = "response_token", default)]
    pub response_token: Patch<FiniteNumber>,
    #[serde(rename = "cache_read_input_token", default)]
    pub cache_read_input_token: Patch<FiniteNumber>,
    #[serde(rename = "cache_write_input_token", default)]
    pub cache_write_input_token: Patch<FiniteNumber>,
    #[serde(rename = "cache_read_audio_input_token", default)]
    pub cache_read_audio_input_token: Patch<FiniteNumber>,
    #[serde(rename = "request_audio_token", default)]
    pub request_audio_token: Patch<FiniteNumber>,
    #[serde(rename = "response_audio_token", default)]
    pub response_audio_token: Patch<FiniteNumber>,
    #[serde(rename = "reasoning_token", default)]
    pub reasoning_token: Patch<FiniteNumber>,
    #[serde(rename = "prediction_accepted_token", default)]
    pub prediction_accepted_token: Patch<FiniteNumber>,
    #[serde(rename = "prediction_rejected_token", default)]
    pub prediction_rejected_token: Patch<FiniteNumber>,
    #[serde(rename = "request_image_token", default)]
    pub request_image_token: Patch<FiniteNumber>,
    #[serde(rename = "response_image_token", default)]
    pub response_image_token: Patch<FiniteNumber>,
    #[serde(rename = "request_text_token", default)]
    pub request_text_token: Patch<FiniteNumber>,
    #[serde(rename = "response_text_token", default)]
    pub response_text_token: Patch<FiniteNumber>,
    #[serde(rename = "cache_read_image_input_token", default)]
    pub cache_read_image_input_token: Patch<FiniteNumber>,
    #[serde(rename = "cache_read_text_input_token", default)]
    pub cache_read_text_input_token: Patch<FiniteNumber>,
    #[serde(rename = "cache_write_text_input_token", default)]
    pub cache_write_text_input_token: Patch<FiniteNumber>,
    #[serde(rename = "cache_write_image_input_token", default)]
    pub cache_write_image_input_token: Patch<FiniteNumber>,
    #[serde(rename = "image", default)]
    pub image: Patch<GatewayRequestPricingMultiplierImage>,
    #[serde(rename = "additional_units", default)]
    pub additional_units: Patch<GatewayRequestPricingMultiplierAdditionalUnits>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayRequestPricingMultiplier {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "default",
            "request_token",
            "response_token",
            "cache_read_input_token",
            "cache_write_input_token",
            "cache_read_audio_input_token",
            "request_audio_token",
            "response_audio_token",
            "reasoning_token",
            "prediction_accepted_token",
            "prediction_rejected_token",
            "request_image_token",
            "response_image_token",
            "request_text_token",
            "response_text_token",
            "cache_read_image_input_token",
            "cache_read_text_input_token",
            "cache_write_text_input_token",
            "cache_write_image_input_token",
            "image",
            "additional_units",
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
        if !self.default.is_unset() {
            map.serialize_entry("default", &self.default)?;
        }
        if !self.request_token.is_unset() {
            map.serialize_entry("request_token", &self.request_token)?;
        }
        if !self.response_token.is_unset() {
            map.serialize_entry("response_token", &self.response_token)?;
        }
        if !self.cache_read_input_token.is_unset() {
            map.serialize_entry("cache_read_input_token", &self.cache_read_input_token)?;
        }
        if !self.cache_write_input_token.is_unset() {
            map.serialize_entry("cache_write_input_token", &self.cache_write_input_token)?;
        }
        if !self.cache_read_audio_input_token.is_unset() {
            map.serialize_entry(
                "cache_read_audio_input_token",
                &self.cache_read_audio_input_token,
            )?;
        }
        if !self.request_audio_token.is_unset() {
            map.serialize_entry("request_audio_token", &self.request_audio_token)?;
        }
        if !self.response_audio_token.is_unset() {
            map.serialize_entry("response_audio_token", &self.response_audio_token)?;
        }
        if !self.reasoning_token.is_unset() {
            map.serialize_entry("reasoning_token", &self.reasoning_token)?;
        }
        if !self.prediction_accepted_token.is_unset() {
            map.serialize_entry("prediction_accepted_token", &self.prediction_accepted_token)?;
        }
        if !self.prediction_rejected_token.is_unset() {
            map.serialize_entry("prediction_rejected_token", &self.prediction_rejected_token)?;
        }
        if !self.request_image_token.is_unset() {
            map.serialize_entry("request_image_token", &self.request_image_token)?;
        }
        if !self.response_image_token.is_unset() {
            map.serialize_entry("response_image_token", &self.response_image_token)?;
        }
        if !self.request_text_token.is_unset() {
            map.serialize_entry("request_text_token", &self.request_text_token)?;
        }
        if !self.response_text_token.is_unset() {
            map.serialize_entry("response_text_token", &self.response_text_token)?;
        }
        if !self.cache_read_image_input_token.is_unset() {
            map.serialize_entry(
                "cache_read_image_input_token",
                &self.cache_read_image_input_token,
            )?;
        }
        if !self.cache_read_text_input_token.is_unset() {
            map.serialize_entry(
                "cache_read_text_input_token",
                &self.cache_read_text_input_token,
            )?;
        }
        if !self.cache_write_text_input_token.is_unset() {
            map.serialize_entry(
                "cache_write_text_input_token",
                &self.cache_write_text_input_token,
            )?;
        }
        if !self.cache_write_image_input_token.is_unset() {
            map.serialize_entry(
                "cache_write_image_input_token",
                &self.cache_write_image_input_token,
            )?;
        }
        if !self.image.is_unset() {
            map.serialize_entry("image", &self.image)?;
        }
        if !self.additional_units.is_unset() {
            map.serialize_entry("additional_units", &self.additional_units)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayRequestPricingMultiplier {
    pub fn builder() -> GatewayRequestPricingMultiplierBuilder {
        GatewayRequestPricingMultiplierBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001994";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayRequestPricingMultiplierBuilder {
    default: Patch<FiniteNumber>,
    request_token: Patch<FiniteNumber>,
    response_token: Patch<FiniteNumber>,
    cache_read_input_token: Patch<FiniteNumber>,
    cache_write_input_token: Patch<FiniteNumber>,
    cache_read_audio_input_token: Patch<FiniteNumber>,
    request_audio_token: Patch<FiniteNumber>,
    response_audio_token: Patch<FiniteNumber>,
    reasoning_token: Patch<FiniteNumber>,
    prediction_accepted_token: Patch<FiniteNumber>,
    prediction_rejected_token: Patch<FiniteNumber>,
    request_image_token: Patch<FiniteNumber>,
    response_image_token: Patch<FiniteNumber>,
    request_text_token: Patch<FiniteNumber>,
    response_text_token: Patch<FiniteNumber>,
    cache_read_image_input_token: Patch<FiniteNumber>,
    cache_read_text_input_token: Patch<FiniteNumber>,
    cache_write_text_input_token: Patch<FiniteNumber>,
    cache_write_image_input_token: Patch<FiniteNumber>,
    image: Patch<GatewayRequestPricingMultiplierImage>,
    additional_units: Patch<GatewayRequestPricingMultiplierAdditionalUnits>,
    extensions: Extensions<JsonValue>,
}
impl GatewayRequestPricingMultiplierBuilder {
    pub fn with_default(mut self, value: Patch<FiniteNumber>) -> Self {
        self.default = value;
        self
    }
    pub fn request_token(mut self, value: Patch<FiniteNumber>) -> Self {
        self.request_token = value;
        self
    }
    pub fn response_token(mut self, value: Patch<FiniteNumber>) -> Self {
        self.response_token = value;
        self
    }
    pub fn cache_read_input_token(mut self, value: Patch<FiniteNumber>) -> Self {
        self.cache_read_input_token = value;
        self
    }
    pub fn cache_write_input_token(mut self, value: Patch<FiniteNumber>) -> Self {
        self.cache_write_input_token = value;
        self
    }
    pub fn cache_read_audio_input_token(mut self, value: Patch<FiniteNumber>) -> Self {
        self.cache_read_audio_input_token = value;
        self
    }
    pub fn request_audio_token(mut self, value: Patch<FiniteNumber>) -> Self {
        self.request_audio_token = value;
        self
    }
    pub fn response_audio_token(mut self, value: Patch<FiniteNumber>) -> Self {
        self.response_audio_token = value;
        self
    }
    pub fn reasoning_token(mut self, value: Patch<FiniteNumber>) -> Self {
        self.reasoning_token = value;
        self
    }
    pub fn prediction_accepted_token(mut self, value: Patch<FiniteNumber>) -> Self {
        self.prediction_accepted_token = value;
        self
    }
    pub fn prediction_rejected_token(mut self, value: Patch<FiniteNumber>) -> Self {
        self.prediction_rejected_token = value;
        self
    }
    pub fn request_image_token(mut self, value: Patch<FiniteNumber>) -> Self {
        self.request_image_token = value;
        self
    }
    pub fn response_image_token(mut self, value: Patch<FiniteNumber>) -> Self {
        self.response_image_token = value;
        self
    }
    pub fn request_text_token(mut self, value: Patch<FiniteNumber>) -> Self {
        self.request_text_token = value;
        self
    }
    pub fn response_text_token(mut self, value: Patch<FiniteNumber>) -> Self {
        self.response_text_token = value;
        self
    }
    pub fn cache_read_image_input_token(mut self, value: Patch<FiniteNumber>) -> Self {
        self.cache_read_image_input_token = value;
        self
    }
    pub fn cache_read_text_input_token(mut self, value: Patch<FiniteNumber>) -> Self {
        self.cache_read_text_input_token = value;
        self
    }
    pub fn cache_write_text_input_token(mut self, value: Patch<FiniteNumber>) -> Self {
        self.cache_write_text_input_token = value;
        self
    }
    pub fn cache_write_image_input_token(mut self, value: Patch<FiniteNumber>) -> Self {
        self.cache_write_image_input_token = value;
        self
    }
    pub fn image(mut self, value: Patch<GatewayRequestPricingMultiplierImage>) -> Self {
        self.image = value;
        self
    }
    pub fn additional_units(
        mut self,
        value: Patch<GatewayRequestPricingMultiplierAdditionalUnits>,
    ) -> Self {
        self.additional_units = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayRequestPricingMultiplier> {
        Ok(GatewayRequestPricingMultiplier {
            default: self.default,
            request_token: self.request_token,
            response_token: self.response_token,
            cache_read_input_token: self.cache_read_input_token,
            cache_write_input_token: self.cache_write_input_token,
            cache_read_audio_input_token: self.cache_read_audio_input_token,
            request_audio_token: self.request_audio_token,
            response_audio_token: self.response_audio_token,
            reasoning_token: self.reasoning_token,
            prediction_accepted_token: self.prediction_accepted_token,
            prediction_rejected_token: self.prediction_rejected_token,
            request_image_token: self.request_image_token,
            response_image_token: self.response_image_token,
            request_text_token: self.request_text_token,
            response_text_token: self.response_text_token,
            cache_read_image_input_token: self.cache_read_image_input_token,
            cache_read_text_input_token: self.cache_read_text_input_token,
            cache_write_text_input_token: self.cache_write_text_input_token,
            cache_write_image_input_token: self.cache_write_image_input_token,
            image: self.image,
            additional_units: self.additional_units,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayRequestPricingMultiplier> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayRequestPricingMultiplier::parse(value, mode)
    }
}
impl fmt::Debug for GatewayRequestPricingMultiplierBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestPricingMultiplierBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayRequestPricingMultiplier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestPricingMultiplier([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002062`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayRequestPricingMultiplierAdditionalUnits {
    #[serde(flatten)]
    pub extensions: Extensions<OpenValue<Nullable<FiniteNumber>>>,
}
impl Serialize for GatewayRequestPricingMultiplierAdditionalUnits {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayRequestPricingMultiplierAdditionalUnits {
    pub fn builder() -> GatewayRequestPricingMultiplierAdditionalUnitsBuilder {
        GatewayRequestPricingMultiplierAdditionalUnitsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002062";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayRequestPricingMultiplierAdditionalUnitsBuilder {
    extensions: Extensions<OpenValue<Nullable<FiniteNumber>>>,
}
impl GatewayRequestPricingMultiplierAdditionalUnitsBuilder {
    pub fn extension(
        mut self,
        key: impl Into<String>,
        value: OpenValue<Nullable<FiniteNumber>>,
    ) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayRequestPricingMultiplierAdditionalUnits> {
        Ok(GatewayRequestPricingMultiplierAdditionalUnits {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayRequestPricingMultiplierAdditionalUnits> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayRequestPricingMultiplierAdditionalUnits::parse(value, mode)
    }
}
impl fmt::Debug for GatewayRequestPricingMultiplierAdditionalUnitsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestPricingMultiplierAdditionalUnitsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayRequestPricingMultiplierAdditionalUnits {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestPricingMultiplierAdditionalUnits([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002055`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayRequestPricingMultiplierImage {
    #[serde(rename = "default", default)]
    pub default: Patch<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayRequestPricingMultiplierImage {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["default"];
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
        if !self.default.is_unset() {
            map.serialize_entry("default", &self.default)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayRequestPricingMultiplierImage {
    pub fn builder() -> GatewayRequestPricingMultiplierImageBuilder {
        GatewayRequestPricingMultiplierImageBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002055";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayRequestPricingMultiplierImageBuilder {
    default: Patch<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayRequestPricingMultiplierImageBuilder {
    pub fn with_default(mut self, value: Patch<FiniteNumber>) -> Self {
        self.default = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayRequestPricingMultiplierImage> {
        Ok(GatewayRequestPricingMultiplierImage {
            default: self.default,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayRequestPricingMultiplierImage> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayRequestPricingMultiplierImage::parse(value, mode)
    }
}
impl fmt::Debug for GatewayRequestPricingMultiplierImageBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestPricingMultiplierImageBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayRequestPricingMultiplierImage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestPricingMultiplierImage([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002069`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayRequestTokenPricing {
    #[serde(rename = "price", default)]
    pub price: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayRequestTokenPricing {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["price"];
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
        if !self.price.is_unset() {
            map.serialize_entry("price", &self.price)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayRequestTokenPricing {
    pub fn builder() -> GatewayRequestTokenPricingBuilder {
        GatewayRequestTokenPricingBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002069";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayRequestTokenPricingBuilder {
    price: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayRequestTokenPricingBuilder {
    pub fn price(mut self, value: Optional<FiniteNumber>) -> Self {
        self.price = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayRequestTokenPricing> {
        Ok(GatewayRequestTokenPricing {
            price: self.price,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayRequestTokenPricing> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayRequestTokenPricing::parse(value, mode)
    }
}
impl fmt::Debug for GatewayRequestTokenPricingBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestTokenPricingBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayRequestTokenPricing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequestTokenPricing([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000317`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayRequiredMetadataKeysParameters {
    #[serde(rename = "metadataKeys")]
    pub metadata_keys: Vec<String>,
    #[serde(rename = "operator")]
    pub operator: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayRequiredMetadataKeysParameters {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["metadataKeys", "operator"];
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
        map.serialize_entry("metadataKeys", &self.metadata_keys)?;
        map.serialize_entry("operator", &self.operator)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayRequiredMetadataKeysParameters {
    pub fn builder() -> GatewayRequiredMetadataKeysParametersBuilder {
        GatewayRequiredMetadataKeysParametersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000317";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayRequiredMetadataKeysParametersBuilder {
    metadata_keys: Option<Vec<String>>,
    operator: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayRequiredMetadataKeysParametersBuilder {
    pub fn metadata_keys(mut self, value: Vec<String>) -> Self {
        self.metadata_keys = Some(value);
        self
    }
    pub fn operator(mut self, value: String) -> Self {
        self.operator = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayRequiredMetadataKeysParameters> {
        Ok(GatewayRequiredMetadataKeysParameters {
            metadata_keys: self
                .metadata_keys
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            operator: self
                .operator
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayRequiredMetadataKeysParameters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayRequiredMetadataKeysParameters::parse(value, mode)
    }
}
impl fmt::Debug for GatewayRequiredMetadataKeysParametersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequiredMetadataKeysParametersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayRequiredMetadataKeysParameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRequiredMetadataKeysParameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006221`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayRoutingCache {
    #[serde(rename = "mode", default)]
    pub mode: Optional<GatewayConfigCacheMode>,
    #[serde(rename = "max_age", default)]
    pub max_age: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayRoutingCache {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["mode", "max_age"];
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
        if !self.mode.is_unset() {
            map.serialize_entry("mode", &self.mode)?;
        }
        if !self.max_age.is_unset() {
            map.serialize_entry("max_age", &self.max_age)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayRoutingCache {
    pub fn builder() -> GatewayRoutingCacheBuilder {
        GatewayRoutingCacheBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006221";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayRoutingCacheBuilder {
    mode: Optional<GatewayConfigCacheMode>,
    max_age: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayRoutingCacheBuilder {
    pub fn mode(mut self, value: Optional<GatewayConfigCacheMode>) -> Self {
        self.mode = value;
        self
    }
    pub fn max_age(mut self, value: Optional<FiniteNumber>) -> Self {
        self.max_age = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayRoutingCache> {
        Ok(GatewayRoutingCache {
            mode: self.mode,
            max_age: self.max_age,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayRoutingCache> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayRoutingCache::parse(value, mode)
    }
}
impl fmt::Debug for GatewayRoutingCacheBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRoutingCacheBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayRoutingCache {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRoutingCache([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006212`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayRoutingConfig {
    #[serde(rename = "retry", default)]
    pub retry: Optional<GatewayRoutingRetry>,
    #[serde(rename = "cache", default)]
    pub cache: Optional<GatewayRoutingCache>,
    #[serde(rename = "strategy", default)]
    pub strategy: Optional<GatewayRoutingStrategy>,
    #[serde(rename = "targets", default)]
    pub targets: Optional<Vec<GatewayRoutingTarget>>,
    #[serde(rename = "provider", default)]
    pub provider: Optional<String>,
    #[serde(rename = "virtual_key", default)]
    pub virtual_key: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayRoutingConfig {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "retry",
            "cache",
            "strategy",
            "targets",
            "provider",
            "virtual_key",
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
        if !self.retry.is_unset() {
            map.serialize_entry("retry", &self.retry)?;
        }
        if !self.cache.is_unset() {
            map.serialize_entry("cache", &self.cache)?;
        }
        if !self.strategy.is_unset() {
            map.serialize_entry("strategy", &self.strategy)?;
        }
        if !self.targets.is_unset() {
            map.serialize_entry("targets", &self.targets)?;
        }
        if !self.provider.is_unset() {
            map.serialize_entry("provider", &self.provider)?;
        }
        if !self.virtual_key.is_unset() {
            map.serialize_entry("virtual_key", &self.virtual_key)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayRoutingConfig {
    pub fn builder() -> GatewayRoutingConfigBuilder {
        GatewayRoutingConfigBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006212";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayRoutingConfigBuilder {
    retry: Optional<GatewayRoutingRetry>,
    cache: Optional<GatewayRoutingCache>,
    strategy: Optional<GatewayRoutingStrategy>,
    targets: Optional<Vec<GatewayRoutingTarget>>,
    provider: Optional<String>,
    virtual_key: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayRoutingConfigBuilder {
    pub fn retry(mut self, value: Optional<GatewayRoutingRetry>) -> Self {
        self.retry = value;
        self
    }
    pub fn cache(mut self, value: Optional<GatewayRoutingCache>) -> Self {
        self.cache = value;
        self
    }
    pub fn strategy(mut self, value: Optional<GatewayRoutingStrategy>) -> Self {
        self.strategy = value;
        self
    }
    pub fn targets(mut self, value: Optional<Vec<GatewayRoutingTarget>>) -> Self {
        self.targets = value;
        self
    }
    pub fn provider(mut self, value: Optional<String>) -> Self {
        self.provider = value;
        self
    }
    pub fn virtual_key(mut self, value: Optional<String>) -> Self {
        self.virtual_key = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayRoutingConfig> {
        Ok(GatewayRoutingConfig {
            retry: self.retry,
            cache: self.cache,
            strategy: self.strategy,
            targets: self.targets,
            provider: self.provider,
            virtual_key: self.virtual_key,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayRoutingConfig> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayRoutingConfig::parse(value, mode)
    }
}
impl fmt::Debug for GatewayRoutingConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRoutingConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayRoutingConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRoutingConfig([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006214`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayRoutingRetry {
    #[serde(rename = "attempts", default)]
    pub attempts: Optional<FiniteNumber>,
    #[serde(rename = "on_status_codes", default)]
    pub on_status_codes: Optional<Vec<FiniteNumber>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayRoutingRetry {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["attempts", "on_status_codes"];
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
        if !self.attempts.is_unset() {
            map.serialize_entry("attempts", &self.attempts)?;
        }
        if !self.on_status_codes.is_unset() {
            map.serialize_entry("on_status_codes", &self.on_status_codes)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayRoutingRetry {
    pub fn builder() -> GatewayRoutingRetryBuilder {
        GatewayRoutingRetryBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006214";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayRoutingRetryBuilder {
    attempts: Optional<FiniteNumber>,
    on_status_codes: Optional<Vec<FiniteNumber>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayRoutingRetryBuilder {
    pub fn attempts(mut self, value: Optional<FiniteNumber>) -> Self {
        self.attempts = value;
        self
    }
    pub fn on_status_codes(mut self, value: Optional<Vec<FiniteNumber>>) -> Self {
        self.on_status_codes = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayRoutingRetry> {
        Ok(GatewayRoutingRetry {
            attempts: self.attempts,
            on_status_codes: self.on_status_codes,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayRoutingRetry> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayRoutingRetry::parse(value, mode)
    }
}
impl fmt::Debug for GatewayRoutingRetryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRoutingRetryBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayRoutingRetry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRoutingRetry([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006227`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayRoutingStrategy {
    #[serde(rename = "mode")]
    pub mode: GatewayConfigStrategy,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayRoutingStrategy {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["mode"];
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
        map.serialize_entry("mode", &self.mode)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayRoutingStrategy {
    pub fn builder() -> GatewayRoutingStrategyBuilder {
        GatewayRoutingStrategyBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006227";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayRoutingStrategyBuilder {
    mode: Option<GatewayConfigStrategy>,
    extensions: Extensions<JsonValue>,
}
impl GatewayRoutingStrategyBuilder {
    pub fn mode(mut self, value: GatewayConfigStrategy) -> Self {
        self.mode = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayRoutingStrategy> {
        Ok(GatewayRoutingStrategy {
            mode: self
                .mode
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayRoutingStrategy> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayRoutingStrategy::parse(value, mode)
    }
}
impl fmt::Debug for GatewayRoutingStrategyBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRoutingStrategyBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayRoutingStrategy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRoutingStrategy([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006231`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayRoutingTarget {
    #[serde(rename = "provider", default)]
    pub provider: Optional<String>,
    #[serde(rename = "virtual_key", default)]
    pub virtual_key: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayRoutingTarget {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["provider", "virtual_key"];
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
        if !self.provider.is_unset() {
            map.serialize_entry("provider", &self.provider)?;
        }
        if !self.virtual_key.is_unset() {
            map.serialize_entry("virtual_key", &self.virtual_key)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayRoutingTarget {
    pub fn builder() -> GatewayRoutingTargetBuilder {
        GatewayRoutingTargetBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006231";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayRoutingTargetBuilder {
    provider: Optional<String>,
    virtual_key: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayRoutingTargetBuilder {
    pub fn provider(mut self, value: Optional<String>) -> Self {
        self.provider = value;
        self
    }
    pub fn virtual_key(mut self, value: Optional<String>) -> Self {
        self.virtual_key = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayRoutingTarget> {
        Ok(GatewayRoutingTarget {
            provider: self.provider,
            virtual_key: self.virtual_key,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayRoutingTarget> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayRoutingTarget::parse(value, mode)
    }
}
impl fmt::Debug for GatewayRoutingTargetBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRoutingTargetBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayRoutingTarget {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayRoutingTarget([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006579`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewaySageMakerConfiguration {
    #[serde(rename = "aws_auth_type")]
    pub aws_auth_type: GatewayBedrockConfigurationAwsAuthType,
    #[serde(rename = "aws_region")]
    pub aws_region: String,
    #[serde(rename = "aws_access_key_id", default)]
    pub aws_access_key_id: Optional<String>,
    #[serde(rename = "aws_secret_access_key", default)]
    pub aws_secret_access_key: Optional<String>,
    #[serde(rename = "aws_role_arn", default)]
    pub aws_role_arn: Optional<String>,
    #[serde(rename = "aws_external_id", default)]
    pub aws_external_id: Patch<String>,
    #[serde(rename = "amzn_sagemaker_custom_attributes", default)]
    pub amzn_sagemaker_custom_attributes: Optional<String>,
    #[serde(rename = "amzn_sagemaker_target_model", default)]
    pub amzn_sagemaker_target_model: Optional<String>,
    #[serde(rename = "amzn_sagemaker_target_variant", default)]
    pub amzn_sagemaker_target_variant: Optional<String>,
    #[serde(rename = "amzn_sagemaker_target_container_hostname", default)]
    pub amzn_sagemaker_target_container_hostname: Optional<String>,
    #[serde(rename = "amzn_sagemaker_inference_id", default)]
    pub amzn_sagemaker_inference_id: Optional<String>,
    #[serde(rename = "amzn_sagemaker_enable_explanations", default)]
    pub amzn_sagemaker_enable_explanations: Optional<String>,
    #[serde(rename = "amzn_sagemaker_inference_component", default)]
    pub amzn_sagemaker_inference_component: Optional<String>,
    #[serde(rename = "amzn_sagemaker_session_id", default)]
    pub amzn_sagemaker_session_id: Optional<String>,
    #[serde(rename = "amzn_sagemaker_model_name", default)]
    pub amzn_sagemaker_model_name: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewaySageMakerConfiguration {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "aws_auth_type",
            "aws_region",
            "aws_access_key_id",
            "aws_secret_access_key",
            "aws_role_arn",
            "aws_external_id",
            "amzn_sagemaker_custom_attributes",
            "amzn_sagemaker_target_model",
            "amzn_sagemaker_target_variant",
            "amzn_sagemaker_target_container_hostname",
            "amzn_sagemaker_inference_id",
            "amzn_sagemaker_enable_explanations",
            "amzn_sagemaker_inference_component",
            "amzn_sagemaker_session_id",
            "amzn_sagemaker_model_name",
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
        map.serialize_entry("aws_auth_type", &self.aws_auth_type)?;
        map.serialize_entry("aws_region", &self.aws_region)?;
        if !self.aws_access_key_id.is_unset() {
            map.serialize_entry("aws_access_key_id", &self.aws_access_key_id)?;
        }
        if !self.aws_secret_access_key.is_unset() {
            map.serialize_entry("aws_secret_access_key", &self.aws_secret_access_key)?;
        }
        if !self.aws_role_arn.is_unset() {
            map.serialize_entry("aws_role_arn", &self.aws_role_arn)?;
        }
        if !self.aws_external_id.is_unset() {
            map.serialize_entry("aws_external_id", &self.aws_external_id)?;
        }
        if !self.amzn_sagemaker_custom_attributes.is_unset() {
            map.serialize_entry(
                "amzn_sagemaker_custom_attributes",
                &self.amzn_sagemaker_custom_attributes,
            )?;
        }
        if !self.amzn_sagemaker_target_model.is_unset() {
            map.serialize_entry(
                "amzn_sagemaker_target_model",
                &self.amzn_sagemaker_target_model,
            )?;
        }
        if !self.amzn_sagemaker_target_variant.is_unset() {
            map.serialize_entry(
                "amzn_sagemaker_target_variant",
                &self.amzn_sagemaker_target_variant,
            )?;
        }
        if !self.amzn_sagemaker_target_container_hostname.is_unset() {
            map.serialize_entry(
                "amzn_sagemaker_target_container_hostname",
                &self.amzn_sagemaker_target_container_hostname,
            )?;
        }
        if !self.amzn_sagemaker_inference_id.is_unset() {
            map.serialize_entry(
                "amzn_sagemaker_inference_id",
                &self.amzn_sagemaker_inference_id,
            )?;
        }
        if !self.amzn_sagemaker_enable_explanations.is_unset() {
            map.serialize_entry(
                "amzn_sagemaker_enable_explanations",
                &self.amzn_sagemaker_enable_explanations,
            )?;
        }
        if !self.amzn_sagemaker_inference_component.is_unset() {
            map.serialize_entry(
                "amzn_sagemaker_inference_component",
                &self.amzn_sagemaker_inference_component,
            )?;
        }
        if !self.amzn_sagemaker_session_id.is_unset() {
            map.serialize_entry("amzn_sagemaker_session_id", &self.amzn_sagemaker_session_id)?;
        }
        if !self.amzn_sagemaker_model_name.is_unset() {
            map.serialize_entry("amzn_sagemaker_model_name", &self.amzn_sagemaker_model_name)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewaySageMakerConfiguration {
    pub fn builder() -> GatewaySageMakerConfigurationBuilder {
        GatewaySageMakerConfigurationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006579";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewaySageMakerConfigurationBuilder {
    aws_auth_type: Option<GatewayBedrockConfigurationAwsAuthType>,
    aws_region: Option<String>,
    aws_access_key_id: Optional<String>,
    aws_secret_access_key: Optional<String>,
    aws_role_arn: Optional<String>,
    aws_external_id: Patch<String>,
    amzn_sagemaker_custom_attributes: Optional<String>,
    amzn_sagemaker_target_model: Optional<String>,
    amzn_sagemaker_target_variant: Optional<String>,
    amzn_sagemaker_target_container_hostname: Optional<String>,
    amzn_sagemaker_inference_id: Optional<String>,
    amzn_sagemaker_enable_explanations: Optional<String>,
    amzn_sagemaker_inference_component: Optional<String>,
    amzn_sagemaker_session_id: Optional<String>,
    amzn_sagemaker_model_name: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewaySageMakerConfigurationBuilder {
    pub fn aws_auth_type(mut self, value: GatewayBedrockConfigurationAwsAuthType) -> Self {
        self.aws_auth_type = Some(value);
        self
    }
    pub fn aws_region(mut self, value: String) -> Self {
        self.aws_region = Some(value);
        self
    }
    pub fn aws_access_key_id(mut self, value: Optional<String>) -> Self {
        self.aws_access_key_id = value;
        self
    }
    pub fn aws_secret_access_key(mut self, value: Optional<String>) -> Self {
        self.aws_secret_access_key = value;
        self
    }
    pub fn aws_role_arn(mut self, value: Optional<String>) -> Self {
        self.aws_role_arn = value;
        self
    }
    pub fn aws_external_id(mut self, value: Patch<String>) -> Self {
        self.aws_external_id = value;
        self
    }
    pub fn amzn_sagemaker_custom_attributes(mut self, value: Optional<String>) -> Self {
        self.amzn_sagemaker_custom_attributes = value;
        self
    }
    pub fn amzn_sagemaker_target_model(mut self, value: Optional<String>) -> Self {
        self.amzn_sagemaker_target_model = value;
        self
    }
    pub fn amzn_sagemaker_target_variant(mut self, value: Optional<String>) -> Self {
        self.amzn_sagemaker_target_variant = value;
        self
    }
    pub fn amzn_sagemaker_target_container_hostname(mut self, value: Optional<String>) -> Self {
        self.amzn_sagemaker_target_container_hostname = value;
        self
    }
    pub fn amzn_sagemaker_inference_id(mut self, value: Optional<String>) -> Self {
        self.amzn_sagemaker_inference_id = value;
        self
    }
    pub fn amzn_sagemaker_enable_explanations(mut self, value: Optional<String>) -> Self {
        self.amzn_sagemaker_enable_explanations = value;
        self
    }
    pub fn amzn_sagemaker_inference_component(mut self, value: Optional<String>) -> Self {
        self.amzn_sagemaker_inference_component = value;
        self
    }
    pub fn amzn_sagemaker_session_id(mut self, value: Optional<String>) -> Self {
        self.amzn_sagemaker_session_id = value;
        self
    }
    pub fn amzn_sagemaker_model_name(mut self, value: Optional<String>) -> Self {
        self.amzn_sagemaker_model_name = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewaySageMakerConfiguration> {
        Ok(GatewaySageMakerConfiguration {
            aws_auth_type: self
                .aws_auth_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            aws_region: self
                .aws_region
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            aws_access_key_id: self.aws_access_key_id,
            aws_secret_access_key: self.aws_secret_access_key,
            aws_role_arn: self.aws_role_arn,
            aws_external_id: self.aws_external_id,
            amzn_sagemaker_custom_attributes: self.amzn_sagemaker_custom_attributes,
            amzn_sagemaker_target_model: self.amzn_sagemaker_target_model,
            amzn_sagemaker_target_variant: self.amzn_sagemaker_target_variant,
            amzn_sagemaker_target_container_hostname: self.amzn_sagemaker_target_container_hostname,
            amzn_sagemaker_inference_id: self.amzn_sagemaker_inference_id,
            amzn_sagemaker_enable_explanations: self.amzn_sagemaker_enable_explanations,
            amzn_sagemaker_inference_component: self.amzn_sagemaker_inference_component,
            amzn_sagemaker_session_id: self.amzn_sagemaker_session_id,
            amzn_sagemaker_model_name: self.amzn_sagemaker_model_name,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewaySageMakerConfiguration> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewaySageMakerConfiguration::parse(value, mode)
    }
}
impl fmt::Debug for GatewaySageMakerConfigurationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewaySageMakerConfigurationBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewaySageMakerConfiguration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewaySageMakerConfiguration([REDACTED])")
    }
}

/// Native typed contract for frozen schema `ts_t000267`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewaySecretFieldRule {
    #[serde(rename = "oneTime", default)]
    pub one_time: Optional<bool>,
    #[serde(rename = "path")]
    pub path: Vec<String>,
    #[serde(rename = "redact")]
    pub redact: GatewaySecretFieldRuleRedact,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewaySecretFieldRule {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["oneTime", "path", "redact"];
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
        if !self.one_time.is_unset() {
            map.serialize_entry("oneTime", &self.one_time)?;
        }
        map.serialize_entry("path", &self.path)?;
        map.serialize_entry("redact", &self.redact)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewaySecretFieldRule {
    pub fn builder() -> GatewaySecretFieldRuleBuilder {
        GatewaySecretFieldRuleBuilder::default()
    }
}
#[derive(Default)]
pub struct GatewaySecretFieldRuleBuilder {
    one_time: Optional<bool>,
    path: Option<Vec<String>>,
    redact: Option<GatewaySecretFieldRuleRedact>,
    extensions: Extensions<JsonValue>,
}
impl GatewaySecretFieldRuleBuilder {
    pub fn one_time(mut self, value: Optional<bool>) -> Self {
        self.one_time = value;
        self
    }
    pub fn path(mut self, value: Vec<String>) -> Self {
        self.path = Some(value);
        self
    }
    pub fn redact(mut self, value: GatewaySecretFieldRuleRedact) -> Self {
        self.redact = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewaySecretFieldRule> {
        Ok(GatewaySecretFieldRule {
            one_time: self.one_time,
            path: self
                .path
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            redact: self
                .redact
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for GatewaySecretFieldRuleBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewaySecretFieldRuleBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewaySecretFieldRule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewaySecretFieldRule([REDACTED])")
    }
}

/// Native typed contract for frozen schema `ts_t000269`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewaySecretFieldRuleRedact {
    Value,
    Subtree,
    Unknown(String),
}
impl GatewaySecretFieldRuleRedact {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Value => "value",
            Self::Subtree => "subtree",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewaySecretFieldRuleRedact {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewaySecretFieldRuleRedact {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "value" => Self::Value,
            "subtree" => Self::Subtree,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewaySecretFieldRuleRedact {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewaySecretFieldRuleRedact([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006154`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewaySecretMapping {
    #[serde(rename = "target_field")]
    pub target_field: String,
    #[serde(rename = "secret_reference_id")]
    pub secret_reference_id: String,
    #[serde(rename = "secret_key", default)]
    pub secret_key: Patch<String>,
    #[serde(rename = "value_format", default)]
    pub value_format: Patch<GatewaySecretMappingValueFormat>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewaySecretMapping {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "target_field",
            "secret_reference_id",
            "secret_key",
            "value_format",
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
        map.serialize_entry("target_field", &self.target_field)?;
        map.serialize_entry("secret_reference_id", &self.secret_reference_id)?;
        if !self.secret_key.is_unset() {
            map.serialize_entry("secret_key", &self.secret_key)?;
        }
        if !self.value_format.is_unset() {
            map.serialize_entry("value_format", &self.value_format)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewaySecretMapping {
    pub fn builder() -> GatewaySecretMappingBuilder {
        GatewaySecretMappingBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006154";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewaySecretMappingBuilder {
    target_field: Option<String>,
    secret_reference_id: Option<String>,
    secret_key: Patch<String>,
    value_format: Patch<GatewaySecretMappingValueFormat>,
    extensions: Extensions<JsonValue>,
}
impl GatewaySecretMappingBuilder {
    pub fn target_field(mut self, value: String) -> Self {
        self.target_field = Some(value);
        self
    }
    pub fn secret_reference_id(mut self, value: String) -> Self {
        self.secret_reference_id = Some(value);
        self
    }
    pub fn secret_key(mut self, value: Patch<String>) -> Self {
        self.secret_key = value;
        self
    }
    pub fn value_format(mut self, value: Patch<GatewaySecretMappingValueFormat>) -> Self {
        self.value_format = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewaySecretMapping> {
        Ok(GatewaySecretMapping {
            target_field: self
                .target_field
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            secret_reference_id: self
                .secret_reference_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            secret_key: self.secret_key,
            value_format: self.value_format,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewaySecretMapping> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewaySecretMapping::parse(value, mode)
    }
}
impl fmt::Debug for GatewaySecretMappingBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewaySecretMappingBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewaySecretMapping {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewaySecretMapping([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006160`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewaySecretMappingValueFormat {
    Json,
    String,
    Unknown(String),
}
impl GatewaySecretMappingValueFormat {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Json => "json",
            Self::String => "string",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewaySecretMappingValueFormat {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewaySecretMappingValueFormat {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "json" => Self::Json,
            "string" => Self::String,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewaySecretMappingValueFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewaySecretMappingValueFormat([REDACTED])")
    }
}

/// Native typed contract for frozen schema `ts_t003900`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewaySecretOperationMetadata {
    #[serde(rename = "request")]
    pub request: Vec<GatewaySecretFieldRule>,
    #[serde(rename = "response")]
    pub response: Vec<GatewaySecretFieldRule>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewaySecretOperationMetadata {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["request", "response"];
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
        map.serialize_entry("request", &self.request)?;
        map.serialize_entry("response", &self.response)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewaySecretOperationMetadata {
    pub fn builder() -> GatewaySecretOperationMetadataBuilder {
        GatewaySecretOperationMetadataBuilder::default()
    }
}
#[derive(Default)]
pub struct GatewaySecretOperationMetadataBuilder {
    request: Option<Vec<GatewaySecretFieldRule>>,
    response: Option<Vec<GatewaySecretFieldRule>>,
    extensions: Extensions<JsonValue>,
}
impl GatewaySecretOperationMetadataBuilder {
    pub fn request(mut self, value: Vec<GatewaySecretFieldRule>) -> Self {
        self.request = Some(value);
        self
    }
    pub fn response(mut self, value: Vec<GatewaySecretFieldRule>) -> Self {
        self.response = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewaySecretOperationMetadata> {
        Ok(GatewaySecretOperationMetadata {
            request: self
                .request
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            response: self
                .response
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for GatewaySecretOperationMetadataBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewaySecretOperationMetadataBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewaySecretOperationMetadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewaySecretOperationMetadata([REDACTED])")
    }
}
