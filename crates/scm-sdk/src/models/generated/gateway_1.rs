//! Generated native models. Regenerate with tools/generate_models.py.
#![allow(clippy::large_enum_variant)]
#![allow(unused_imports)]
use super::support::*;
use super::*;
use crate::data::{FiniteNumber, JsonObject, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract for frozen schema `s000035`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AIGatewayChartFilters {
    #[serde(rename = "traceId", default)]
    pub trace_id: Optional<String>,
    #[serde(rename = "metadata", default)]
    pub metadata: Optional<TypedMap<String>>,
    #[serde(rename = "statusCodes", default)]
    pub status_codes: Optional<Vec<FiniteNumber>>,
    #[serde(rename = "apiKeyIds", default)]
    pub api_key_ids: Optional<Vec<String>>,
    #[serde(rename = "aiOrgModels", default)]
    pub ai_org_models: Optional<Vec<String>>,
    #[serde(rename = "totalUnitsMin", default)]
    pub total_units_min: Optional<FiniteNumber>,
    #[serde(rename = "totalUnitsMax", default)]
    pub total_units_max: Optional<FiniteNumber>,
    #[serde(rename = "costMin", default)]
    pub cost_min: Optional<FiniteNumber>,
    #[serde(rename = "costMax", default)]
    pub cost_max: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AIGatewayChartFilters {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "traceId",
            "metadata",
            "statusCodes",
            "apiKeyIds",
            "aiOrgModels",
            "totalUnitsMin",
            "totalUnitsMax",
            "costMin",
            "costMax",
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
        if !self.trace_id.is_unset() {
            map.serialize_entry("traceId", &self.trace_id)?;
        }
        if !self.metadata.is_unset() {
            map.serialize_entry("metadata", &self.metadata)?;
        }
        if !self.status_codes.is_unset() {
            map.serialize_entry("statusCodes", &self.status_codes)?;
        }
        if !self.api_key_ids.is_unset() {
            map.serialize_entry("apiKeyIds", &self.api_key_ids)?;
        }
        if !self.ai_org_models.is_unset() {
            map.serialize_entry("aiOrgModels", &self.ai_org_models)?;
        }
        if !self.total_units_min.is_unset() {
            map.serialize_entry("totalUnitsMin", &self.total_units_min)?;
        }
        if !self.total_units_max.is_unset() {
            map.serialize_entry("totalUnitsMax", &self.total_units_max)?;
        }
        if !self.cost_min.is_unset() {
            map.serialize_entry("costMin", &self.cost_min)?;
        }
        if !self.cost_max.is_unset() {
            map.serialize_entry("costMax", &self.cost_max)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AIGatewayChartFilters {
    pub fn builder() -> AIGatewayChartFiltersBuilder {
        AIGatewayChartFiltersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000035";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AIGatewayChartFiltersBuilder {
    trace_id: Optional<String>,
    metadata: Optional<TypedMap<String>>,
    status_codes: Optional<Vec<FiniteNumber>>,
    api_key_ids: Optional<Vec<String>>,
    ai_org_models: Optional<Vec<String>>,
    total_units_min: Optional<FiniteNumber>,
    total_units_max: Optional<FiniteNumber>,
    cost_min: Optional<FiniteNumber>,
    cost_max: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl AIGatewayChartFiltersBuilder {
    pub fn trace_id(mut self, value: Optional<String>) -> Self {
        self.trace_id = value;
        self
    }
    pub fn metadata(mut self, value: Optional<TypedMap<String>>) -> Self {
        self.metadata = value;
        self
    }
    pub fn status_codes(mut self, value: Optional<Vec<FiniteNumber>>) -> Self {
        self.status_codes = value;
        self
    }
    pub fn api_key_ids(mut self, value: Optional<Vec<String>>) -> Self {
        self.api_key_ids = value;
        self
    }
    pub fn ai_org_models(mut self, value: Optional<Vec<String>>) -> Self {
        self.ai_org_models = value;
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
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AIGatewayChartFilters> {
        Ok(AIGatewayChartFilters {
            trace_id: self.trace_id,
            metadata: self.metadata,
            status_codes: self.status_codes,
            api_key_ids: self.api_key_ids,
            ai_org_models: self.ai_org_models,
            total_units_min: self.total_units_min,
            total_units_max: self.total_units_max,
            cost_min: self.cost_min,
            cost_max: self.cost_max,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AIGatewayChartFilters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AIGatewayChartFilters::parse(value, mode)
    }
}
impl fmt::Debug for AIGatewayChartFiltersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AIGatewayChartFiltersBuilder([REDACTED])")
    }
}
impl fmt::Debug for AIGatewayChartFilters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AIGatewayChartFilters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007707`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AuthSettingsResponse {
    #[serde(rename = "success")]
    pub success: bool,
    #[serde(rename = "data")]
    pub data: TypedMap<JsonValue>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AuthSettingsResponse {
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
impl AuthSettingsResponse {
    pub fn builder() -> AuthSettingsResponseBuilder {
        AuthSettingsResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007707";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AuthSettingsResponseBuilder {
    success: Option<bool>,
    data: Option<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl AuthSettingsResponseBuilder {
    pub fn success(mut self, value: bool) -> Self {
        self.success = Some(value);
        self
    }
    pub fn data(mut self, value: TypedMap<JsonValue>) -> Self {
        self.data = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AuthSettingsResponse> {
        Ok(AuthSettingsResponse {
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
    ) -> crate::Result<AuthSettingsResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AuthSettingsResponse::parse(value, mode)
    }
}
impl fmt::Debug for AuthSettingsResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthSettingsResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for AuthSettingsResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthSettingsResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006778`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CacheHitTrendResponse {
    #[serde(rename = "success")]
    pub success: bool,
    #[serde(rename = "data")]
    pub data: CacheHitTrendResponseData,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CacheHitTrendResponse {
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
impl CacheHitTrendResponse {
    pub fn builder() -> CacheHitTrendResponseBuilder {
        CacheHitTrendResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006778";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CacheHitTrendResponseBuilder {
    success: Option<bool>,
    data: Option<CacheHitTrendResponseData>,
    extensions: Extensions<JsonValue>,
}
impl CacheHitTrendResponseBuilder {
    pub fn success(mut self, value: bool) -> Self {
        self.success = Some(value);
        self
    }
    pub fn data(mut self, value: CacheHitTrendResponseData) -> Self {
        self.data = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CacheHitTrendResponse> {
        Ok(CacheHitTrendResponse {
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
    ) -> crate::Result<CacheHitTrendResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CacheHitTrendResponse::parse(value, mode)
    }
}
impl fmt::Debug for CacheHitTrendResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CacheHitTrendResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for CacheHitTrendResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CacheHitTrendResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006781`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CacheHitTrendResponseData {
    #[serde(rename = "trend")]
    pub trend: Vec<CacheHitTrendResponseDataTrendItem>,
    #[serde(rename = "total")]
    pub total: FiniteNumber,
    #[serde(rename = "summary")]
    pub summary: CacheHitTrendResponseDataSummary,
    #[serde(rename = "isQuotaExceeded")]
    pub is_quota_exceeded: bool,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CacheHitTrendResponseData {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["trend", "total", "summary", "isQuotaExceeded"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("trend", &self.trend)?;
        map.serialize_entry("total", &self.total)?;
        map.serialize_entry("summary", &self.summary)?;
        map.serialize_entry("isQuotaExceeded", &self.is_quota_exceeded)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CacheHitTrendResponseData {
    pub fn builder() -> CacheHitTrendResponseDataBuilder {
        CacheHitTrendResponseDataBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006781";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CacheHitTrendResponseDataBuilder {
    trend: Option<Vec<CacheHitTrendResponseDataTrendItem>>,
    total: Option<FiniteNumber>,
    summary: Option<CacheHitTrendResponseDataSummary>,
    is_quota_exceeded: Option<bool>,
    extensions: Extensions<JsonValue>,
}
impl CacheHitTrendResponseDataBuilder {
    pub fn trend(mut self, value: Vec<CacheHitTrendResponseDataTrendItem>) -> Self {
        self.trend = Some(value);
        self
    }
    pub fn total(mut self, value: FiniteNumber) -> Self {
        self.total = Some(value);
        self
    }
    pub fn summary(mut self, value: CacheHitTrendResponseDataSummary) -> Self {
        self.summary = Some(value);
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
    pub fn build(self) -> crate::Result<CacheHitTrendResponseData> {
        Ok(CacheHitTrendResponseData {
            trend: self
                .trend
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total: self
                .total
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            summary: self
                .summary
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
    ) -> crate::Result<CacheHitTrendResponseData> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CacheHitTrendResponseData::parse(value, mode)
    }
}
impl fmt::Debug for CacheHitTrendResponseDataBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CacheHitTrendResponseDataBuilder([REDACTED])")
    }
}
impl fmt::Debug for CacheHitTrendResponseData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CacheHitTrendResponseData([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006793`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CacheHitTrendResponseDataSummary {
    #[serde(rename = "totalCacheHits")]
    pub total_cache_hits: FiniteNumber,
    #[serde(rename = "hitRate")]
    pub hit_rate: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CacheHitTrendResponseDataSummary {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["totalCacheHits", "hitRate"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("totalCacheHits", &self.total_cache_hits)?;
        map.serialize_entry("hitRate", &self.hit_rate)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CacheHitTrendResponseDataSummary {
    pub fn builder() -> CacheHitTrendResponseDataSummaryBuilder {
        CacheHitTrendResponseDataSummaryBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006793";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CacheHitTrendResponseDataSummaryBuilder {
    total_cache_hits: Option<FiniteNumber>,
    hit_rate: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl CacheHitTrendResponseDataSummaryBuilder {
    pub fn total_cache_hits(mut self, value: FiniteNumber) -> Self {
        self.total_cache_hits = Some(value);
        self
    }
    pub fn hit_rate(mut self, value: FiniteNumber) -> Self {
        self.hit_rate = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CacheHitTrendResponseDataSummary> {
        Ok(CacheHitTrendResponseDataSummary {
            total_cache_hits: self
                .total_cache_hits
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            hit_rate: self
                .hit_rate
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CacheHitTrendResponseDataSummary> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CacheHitTrendResponseDataSummary::parse(value, mode)
    }
}
impl fmt::Debug for CacheHitTrendResponseDataSummaryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CacheHitTrendResponseDataSummaryBuilder([REDACTED])")
    }
}
impl fmt::Debug for CacheHitTrendResponseDataSummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CacheHitTrendResponseDataSummary([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006784`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CacheHitTrendResponseDataTrendItem {
    #[serde(rename = "x")]
    pub x: String,
    #[serde(rename = "simpleHits")]
    pub simple_hits: FiniteNumber,
    #[serde(rename = "semanticHits")]
    pub semantic_hits: FiniteNumber,
    #[serde(rename = "hitRate")]
    pub hit_rate: FiniteNumber,
    #[serde(rename = "cumulativeSimpleHitSavings")]
    pub cumulative_simple_hit_savings: FiniteNumber,
    #[serde(rename = "cumulativeSemanticHitSavings")]
    pub cumulative_semantic_hit_savings: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CacheHitTrendResponseDataTrendItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "x",
            "simpleHits",
            "semanticHits",
            "hitRate",
            "cumulativeSimpleHitSavings",
            "cumulativeSemanticHitSavings",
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
        map.serialize_entry("x", &self.x)?;
        map.serialize_entry("simpleHits", &self.simple_hits)?;
        map.serialize_entry("semanticHits", &self.semantic_hits)?;
        map.serialize_entry("hitRate", &self.hit_rate)?;
        map.serialize_entry(
            "cumulativeSimpleHitSavings",
            &self.cumulative_simple_hit_savings,
        )?;
        map.serialize_entry(
            "cumulativeSemanticHitSavings",
            &self.cumulative_semantic_hit_savings,
        )?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CacheHitTrendResponseDataTrendItem {
    pub fn builder() -> CacheHitTrendResponseDataTrendItemBuilder {
        CacheHitTrendResponseDataTrendItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006784";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CacheHitTrendResponseDataTrendItemBuilder {
    x: Option<String>,
    simple_hits: Option<FiniteNumber>,
    semantic_hits: Option<FiniteNumber>,
    hit_rate: Option<FiniteNumber>,
    cumulative_simple_hit_savings: Option<FiniteNumber>,
    cumulative_semantic_hit_savings: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl CacheHitTrendResponseDataTrendItemBuilder {
    pub fn x(mut self, value: String) -> Self {
        self.x = Some(value);
        self
    }
    pub fn simple_hits(mut self, value: FiniteNumber) -> Self {
        self.simple_hits = Some(value);
        self
    }
    pub fn semantic_hits(mut self, value: FiniteNumber) -> Self {
        self.semantic_hits = Some(value);
        self
    }
    pub fn hit_rate(mut self, value: FiniteNumber) -> Self {
        self.hit_rate = Some(value);
        self
    }
    pub fn cumulative_simple_hit_savings(mut self, value: FiniteNumber) -> Self {
        self.cumulative_simple_hit_savings = Some(value);
        self
    }
    pub fn cumulative_semantic_hit_savings(mut self, value: FiniteNumber) -> Self {
        self.cumulative_semantic_hit_savings = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CacheHitTrendResponseDataTrendItem> {
        Ok(CacheHitTrendResponseDataTrendItem {
            x: self
                .x
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            simple_hits: self
                .simple_hits
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            semantic_hits: self
                .semantic_hits
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            hit_rate: self
                .hit_rate
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            cumulative_simple_hit_savings: self
                .cumulative_simple_hit_savings
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            cumulative_semantic_hit_savings: self
                .cumulative_semantic_hit_savings
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CacheHitTrendResponseDataTrendItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CacheHitTrendResponseDataTrendItem::parse(value, mode)
    }
}
impl fmt::Debug for CacheHitTrendResponseDataTrendItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CacheHitTrendResponseDataTrendItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for CacheHitTrendResponseDataTrendItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CacheHitTrendResponseDataTrendItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006766`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CacheSummaryResponse {
    #[serde(rename = "success")]
    pub success: bool,
    #[serde(rename = "data")]
    pub data: CacheSummaryResponseData,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CacheSummaryResponse {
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
impl CacheSummaryResponse {
    pub fn builder() -> CacheSummaryResponseBuilder {
        CacheSummaryResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006766";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CacheSummaryResponseBuilder {
    success: Option<bool>,
    data: Option<CacheSummaryResponseData>,
    extensions: Extensions<JsonValue>,
}
impl CacheSummaryResponseBuilder {
    pub fn success(mut self, value: bool) -> Self {
        self.success = Some(value);
        self
    }
    pub fn data(mut self, value: CacheSummaryResponseData) -> Self {
        self.data = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CacheSummaryResponse> {
        Ok(CacheSummaryResponse {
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
    ) -> crate::Result<CacheSummaryResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CacheSummaryResponse::parse(value, mode)
    }
}
impl fmt::Debug for CacheSummaryResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CacheSummaryResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for CacheSummaryResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CacheSummaryResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006769`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CacheSummaryResponseData {
    #[serde(rename = "summary")]
    pub summary: CacheSummaryResponseDataSummary,
    #[serde(rename = "isQuotaExceeded")]
    pub is_quota_exceeded: bool,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CacheSummaryResponseData {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["summary", "isQuotaExceeded"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("summary", &self.summary)?;
        map.serialize_entry("isQuotaExceeded", &self.is_quota_exceeded)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CacheSummaryResponseData {
    pub fn builder() -> CacheSummaryResponseDataBuilder {
        CacheSummaryResponseDataBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006769";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CacheSummaryResponseDataBuilder {
    summary: Option<CacheSummaryResponseDataSummary>,
    is_quota_exceeded: Option<bool>,
    extensions: Extensions<JsonValue>,
}
impl CacheSummaryResponseDataBuilder {
    pub fn summary(mut self, value: CacheSummaryResponseDataSummary) -> Self {
        self.summary = Some(value);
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
    pub fn build(self) -> crate::Result<CacheSummaryResponseData> {
        Ok(CacheSummaryResponseData {
            summary: self
                .summary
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
    ) -> crate::Result<CacheSummaryResponseData> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CacheSummaryResponseData::parse(value, mode)
    }
}
impl fmt::Debug for CacheSummaryResponseDataBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CacheSummaryResponseDataBuilder([REDACTED])")
    }
}
impl fmt::Debug for CacheSummaryResponseData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CacheSummaryResponseData([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006771`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CacheSummaryResponseDataSummary {
    #[serde(rename = "cacheHits")]
    pub cache_hits: FiniteNumber,
    #[serde(rename = "avgCacheLatency")]
    pub avg_cache_latency: Nullable<FiniteNumber>,
    #[serde(rename = "totalRequests")]
    pub total_requests: FiniteNumber,
    #[serde(rename = "cacheSpeedup")]
    pub cache_speedup: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CacheSummaryResponseDataSummary {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "cacheHits",
            "avgCacheLatency",
            "totalRequests",
            "cacheSpeedup",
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
        map.serialize_entry("cacheHits", &self.cache_hits)?;
        map.serialize_entry("avgCacheLatency", &self.avg_cache_latency)?;
        map.serialize_entry("totalRequests", &self.total_requests)?;
        map.serialize_entry("cacheSpeedup", &self.cache_speedup)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CacheSummaryResponseDataSummary {
    pub fn builder() -> CacheSummaryResponseDataSummaryBuilder {
        CacheSummaryResponseDataSummaryBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006771";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CacheSummaryResponseDataSummaryBuilder {
    cache_hits: Option<FiniteNumber>,
    avg_cache_latency: Option<Nullable<FiniteNumber>>,
    total_requests: Option<FiniteNumber>,
    cache_speedup: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl CacheSummaryResponseDataSummaryBuilder {
    pub fn cache_hits(mut self, value: FiniteNumber) -> Self {
        self.cache_hits = Some(value);
        self
    }
    pub fn avg_cache_latency(mut self, value: Nullable<FiniteNumber>) -> Self {
        self.avg_cache_latency = Some(value);
        self
    }
    pub fn total_requests(mut self, value: FiniteNumber) -> Self {
        self.total_requests = Some(value);
        self
    }
    pub fn cache_speedup(mut self, value: FiniteNumber) -> Self {
        self.cache_speedup = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CacheSummaryResponseDataSummary> {
        Ok(CacheSummaryResponseDataSummary {
            cache_hits: self
                .cache_hits
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            avg_cache_latency: self
                .avg_cache_latency
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total_requests: self
                .total_requests
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            cache_speedup: self
                .cache_speedup
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CacheSummaryResponseDataSummary> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CacheSummaryResponseDataSummary::parse(value, mode)
    }
}
impl fmt::Debug for CacheSummaryResponseDataSummaryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CacheSummaryResponseDataSummaryBuilder([REDACTED])")
    }
}
impl fmt::Debug for CacheSummaryResponseDataSummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CacheSummaryResponseDataSummary([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006675`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CostChartResponse {
    #[serde(rename = "success")]
    pub success: bool,
    #[serde(rename = "data")]
    pub data: CostChartResponseData,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CostChartResponse {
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
impl CostChartResponse {
    pub fn builder() -> CostChartResponseBuilder {
        CostChartResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006675";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CostChartResponseBuilder {
    success: Option<bool>,
    data: Option<CostChartResponseData>,
    extensions: Extensions<JsonValue>,
}
impl CostChartResponseBuilder {
    pub fn success(mut self, value: bool) -> Self {
        self.success = Some(value);
        self
    }
    pub fn data(mut self, value: CostChartResponseData) -> Self {
        self.data = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CostChartResponse> {
        Ok(CostChartResponse {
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
    ) -> crate::Result<CostChartResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CostChartResponse::parse(value, mode)
    }
}
impl fmt::Debug for CostChartResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CostChartResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for CostChartResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CostChartResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006678`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CostChartResponseData {
    #[serde(rename = "records")]
    pub records: Vec<GatewayChartRecord>,
    #[serde(rename = "total")]
    pub total: FiniteNumber,
    #[serde(rename = "avg")]
    pub avg: FiniteNumber,
    #[serde(rename = "isQuotaExceeded")]
    pub is_quota_exceeded: bool,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CostChartResponseData {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["records", "total", "avg", "isQuotaExceeded"];
        if self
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
        map.serialize_entry("avg", &self.avg)?;
        map.serialize_entry("isQuotaExceeded", &self.is_quota_exceeded)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CostChartResponseData {
    pub fn builder() -> CostChartResponseDataBuilder {
        CostChartResponseDataBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006678";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CostChartResponseDataBuilder {
    records: Option<Vec<GatewayChartRecord>>,
    total: Option<FiniteNumber>,
    avg: Option<FiniteNumber>,
    is_quota_exceeded: Option<bool>,
    extensions: Extensions<JsonValue>,
}
impl CostChartResponseDataBuilder {
    pub fn records(mut self, value: Vec<GatewayChartRecord>) -> Self {
        self.records = Some(value);
        self
    }
    pub fn total(mut self, value: FiniteNumber) -> Self {
        self.total = Some(value);
        self
    }
    pub fn avg(mut self, value: FiniteNumber) -> Self {
        self.avg = Some(value);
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
    pub fn build(self) -> crate::Result<CostChartResponseData> {
        Ok(CostChartResponseData {
            records: self
                .records
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total: self
                .total
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            avg: self
                .avg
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
    ) -> crate::Result<CostChartResponseData> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CostChartResponseData::parse(value, mode)
    }
}
impl fmt::Debug for CostChartResponseDataBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CostChartResponseDataBuilder([REDACTED])")
    }
}
impl fmt::Debug for CostChartResponseData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CostChartResponseData([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006684`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CountChartResponse {
    #[serde(rename = "success")]
    pub success: bool,
    #[serde(rename = "data")]
    pub data: CountChartResponseData,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CountChartResponse {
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
impl CountChartResponse {
    pub fn builder() -> CountChartResponseBuilder {
        CountChartResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006684";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CountChartResponseBuilder {
    success: Option<bool>,
    data: Option<CountChartResponseData>,
    extensions: Extensions<JsonValue>,
}
impl CountChartResponseBuilder {
    pub fn success(mut self, value: bool) -> Self {
        self.success = Some(value);
        self
    }
    pub fn data(mut self, value: CountChartResponseData) -> Self {
        self.data = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CountChartResponse> {
        Ok(CountChartResponse {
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
    ) -> crate::Result<CountChartResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CountChartResponse::parse(value, mode)
    }
}
impl fmt::Debug for CountChartResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CountChartResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for CountChartResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CountChartResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006687`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CountChartResponseData {
    #[serde(rename = "records")]
    pub records: Vec<GatewayChartRecord>,
    #[serde(rename = "total")]
    pub total: Nullable<FiniteNumber>,
    #[serde(rename = "total_llm_count", default)]
    pub total_llm_count: Optional<FiniteNumber>,
    #[serde(rename = "total_mcp_count", default)]
    pub total_mcp_count: Optional<FiniteNumber>,
    #[serde(rename = "total_a2a_count", default)]
    pub total_a2a_count: Optional<FiniteNumber>,
    #[serde(rename = "total_llm_error_count", default)]
    pub total_llm_error_count: Optional<FiniteNumber>,
    #[serde(rename = "total_mcp_error_count", default)]
    pub total_mcp_error_count: Optional<FiniteNumber>,
    #[serde(rename = "total_a2a_error_count", default)]
    pub total_a2a_error_count: Optional<FiniteNumber>,
    #[serde(rename = "isQuotaExceeded")]
    pub is_quota_exceeded: bool,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CountChartResponseData {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "records",
            "total",
            "total_llm_count",
            "total_mcp_count",
            "total_a2a_count",
            "total_llm_error_count",
            "total_mcp_error_count",
            "total_a2a_error_count",
            "isQuotaExceeded",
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
        map.serialize_entry("records", &self.records)?;
        map.serialize_entry("total", &self.total)?;
        if !self.total_llm_count.is_unset() {
            map.serialize_entry("total_llm_count", &self.total_llm_count)?;
        }
        if !self.total_mcp_count.is_unset() {
            map.serialize_entry("total_mcp_count", &self.total_mcp_count)?;
        }
        if !self.total_a2a_count.is_unset() {
            map.serialize_entry("total_a2a_count", &self.total_a2a_count)?;
        }
        if !self.total_llm_error_count.is_unset() {
            map.serialize_entry("total_llm_error_count", &self.total_llm_error_count)?;
        }
        if !self.total_mcp_error_count.is_unset() {
            map.serialize_entry("total_mcp_error_count", &self.total_mcp_error_count)?;
        }
        if !self.total_a2a_error_count.is_unset() {
            map.serialize_entry("total_a2a_error_count", &self.total_a2a_error_count)?;
        }
        map.serialize_entry("isQuotaExceeded", &self.is_quota_exceeded)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CountChartResponseData {
    pub fn builder() -> CountChartResponseDataBuilder {
        CountChartResponseDataBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006687";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CountChartResponseDataBuilder {
    records: Option<Vec<GatewayChartRecord>>,
    total: Option<Nullable<FiniteNumber>>,
    total_llm_count: Optional<FiniteNumber>,
    total_mcp_count: Optional<FiniteNumber>,
    total_a2a_count: Optional<FiniteNumber>,
    total_llm_error_count: Optional<FiniteNumber>,
    total_mcp_error_count: Optional<FiniteNumber>,
    total_a2a_error_count: Optional<FiniteNumber>,
    is_quota_exceeded: Option<bool>,
    extensions: Extensions<JsonValue>,
}
impl CountChartResponseDataBuilder {
    pub fn records(mut self, value: Vec<GatewayChartRecord>) -> Self {
        self.records = Some(value);
        self
    }
    pub fn total(mut self, value: Nullable<FiniteNumber>) -> Self {
        self.total = Some(value);
        self
    }
    pub fn total_llm_count(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total_llm_count = value;
        self
    }
    pub fn total_mcp_count(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total_mcp_count = value;
        self
    }
    pub fn total_a2a_count(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total_a2a_count = value;
        self
    }
    pub fn total_llm_error_count(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total_llm_error_count = value;
        self
    }
    pub fn total_mcp_error_count(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total_mcp_error_count = value;
        self
    }
    pub fn total_a2a_error_count(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total_a2a_error_count = value;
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
    pub fn build(self) -> crate::Result<CountChartResponseData> {
        Ok(CountChartResponseData {
            records: self
                .records
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total: self
                .total
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total_llm_count: self.total_llm_count,
            total_mcp_count: self.total_mcp_count,
            total_a2a_count: self.total_a2a_count,
            total_llm_error_count: self.total_llm_error_count,
            total_mcp_error_count: self.total_mcp_error_count,
            total_a2a_error_count: self.total_a2a_error_count,
            is_quota_exceeded: self
                .is_quota_exceeded
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CountChartResponseData> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CountChartResponseData::parse(value, mode)
    }
}
impl fmt::Debug for CountChartResponseDataBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CountChartResponseDataBuilder([REDACTED])")
    }
}
impl fmt::Debug for CountChartResponseData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CountChartResponseData([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000581`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ErrorCategoryTrendsResponse {
    #[serde(rename = "success")]
    pub success: bool,
    #[serde(rename = "data")]
    pub data: ErrorCategoryTrendsResponseData,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ErrorCategoryTrendsResponse {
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
impl ErrorCategoryTrendsResponse {
    pub fn builder() -> ErrorCategoryTrendsResponseBuilder {
        ErrorCategoryTrendsResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000581";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ErrorCategoryTrendsResponseBuilder {
    success: Option<bool>,
    data: Option<ErrorCategoryTrendsResponseData>,
    extensions: Extensions<JsonValue>,
}
impl ErrorCategoryTrendsResponseBuilder {
    pub fn success(mut self, value: bool) -> Self {
        self.success = Some(value);
        self
    }
    pub fn data(mut self, value: ErrorCategoryTrendsResponseData) -> Self {
        self.data = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ErrorCategoryTrendsResponse> {
        Ok(ErrorCategoryTrendsResponse {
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
    ) -> crate::Result<ErrorCategoryTrendsResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ErrorCategoryTrendsResponse::parse(value, mode)
    }
}
impl fmt::Debug for ErrorCategoryTrendsResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ErrorCategoryTrendsResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ErrorCategoryTrendsResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ErrorCategoryTrendsResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000584`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ErrorCategoryTrendsResponseData {
    #[serde(rename = "summary")]
    pub summary: ErrorCategoryTrendsResponseDataSummary,
    #[serde(rename = "trend")]
    pub trend: Vec<ErrorCategoryTrendsResponseDataTrendItem>,
    #[serde(rename = "isQuotaExceeded")]
    pub is_quota_exceeded: bool,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ErrorCategoryTrendsResponseData {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["summary", "trend", "isQuotaExceeded"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("summary", &self.summary)?;
        map.serialize_entry("trend", &self.trend)?;
        map.serialize_entry("isQuotaExceeded", &self.is_quota_exceeded)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ErrorCategoryTrendsResponseData {
    pub fn builder() -> ErrorCategoryTrendsResponseDataBuilder {
        ErrorCategoryTrendsResponseDataBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000584";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ErrorCategoryTrendsResponseDataBuilder {
    summary: Option<ErrorCategoryTrendsResponseDataSummary>,
    trend: Option<Vec<ErrorCategoryTrendsResponseDataTrendItem>>,
    is_quota_exceeded: Option<bool>,
    extensions: Extensions<JsonValue>,
}
impl ErrorCategoryTrendsResponseDataBuilder {
    pub fn summary(mut self, value: ErrorCategoryTrendsResponseDataSummary) -> Self {
        self.summary = Some(value);
        self
    }
    pub fn trend(mut self, value: Vec<ErrorCategoryTrendsResponseDataTrendItem>) -> Self {
        self.trend = Some(value);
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
    pub fn build(self) -> crate::Result<ErrorCategoryTrendsResponseData> {
        Ok(ErrorCategoryTrendsResponseData {
            summary: self
                .summary
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            trend: self
                .trend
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
    ) -> crate::Result<ErrorCategoryTrendsResponseData> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ErrorCategoryTrendsResponseData::parse(value, mode)
    }
}
impl fmt::Debug for ErrorCategoryTrendsResponseDataBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ErrorCategoryTrendsResponseDataBuilder([REDACTED])")
    }
}
impl fmt::Debug for ErrorCategoryTrendsResponseData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ErrorCategoryTrendsResponseData([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000586`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ErrorCategoryTrendsResponseDataSummary {
    #[serde(rename = "totalErrors")]
    pub total_errors: FiniteNumber,
    #[serde(rename = "totalUniqueErrorCodes")]
    pub total_unique_error_codes: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ErrorCategoryTrendsResponseDataSummary {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["totalErrors", "totalUniqueErrorCodes"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("totalErrors", &self.total_errors)?;
        map.serialize_entry("totalUniqueErrorCodes", &self.total_unique_error_codes)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ErrorCategoryTrendsResponseDataSummary {
    pub fn builder() -> ErrorCategoryTrendsResponseDataSummaryBuilder {
        ErrorCategoryTrendsResponseDataSummaryBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000586";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ErrorCategoryTrendsResponseDataSummaryBuilder {
    total_errors: Option<FiniteNumber>,
    total_unique_error_codes: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl ErrorCategoryTrendsResponseDataSummaryBuilder {
    pub fn total_errors(mut self, value: FiniteNumber) -> Self {
        self.total_errors = Some(value);
        self
    }
    pub fn total_unique_error_codes(mut self, value: FiniteNumber) -> Self {
        self.total_unique_error_codes = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ErrorCategoryTrendsResponseDataSummary> {
        Ok(ErrorCategoryTrendsResponseDataSummary {
            total_errors: self
                .total_errors
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total_unique_error_codes: self
                .total_unique_error_codes
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ErrorCategoryTrendsResponseDataSummary> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ErrorCategoryTrendsResponseDataSummary::parse(value, mode)
    }
}
impl fmt::Debug for ErrorCategoryTrendsResponseDataSummaryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ErrorCategoryTrendsResponseDataSummaryBuilder([REDACTED])")
    }
}
impl fmt::Debug for ErrorCategoryTrendsResponseDataSummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ErrorCategoryTrendsResponseDataSummary([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000577`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ErrorCategoryTrendsResponseDataTrendItem {
    #[serde(rename = "response_status_code")]
    pub response_status_code: FiniteNumber,
    #[serde(rename = "count")]
    pub count: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ErrorCategoryTrendsResponseDataTrendItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["response_status_code", "count"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("response_status_code", &self.response_status_code)?;
        map.serialize_entry("count", &self.count)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ErrorCategoryTrendsResponseDataTrendItem {
    pub fn builder() -> ErrorCategoryTrendsResponseDataTrendItemBuilder {
        ErrorCategoryTrendsResponseDataTrendItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000577";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ErrorCategoryTrendsResponseDataTrendItemBuilder {
    response_status_code: Option<FiniteNumber>,
    count: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl ErrorCategoryTrendsResponseDataTrendItemBuilder {
    pub fn response_status_code(mut self, value: FiniteNumber) -> Self {
        self.response_status_code = Some(value);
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
    pub fn build(self) -> crate::Result<ErrorCategoryTrendsResponseDataTrendItem> {
        Ok(ErrorCategoryTrendsResponseDataTrendItem {
            response_status_code: self
                .response_status_code
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            count: self
                .count
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ErrorCategoryTrendsResponseDataTrendItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ErrorCategoryTrendsResponseDataTrendItem::parse(value, mode)
    }
}
impl fmt::Debug for ErrorCategoryTrendsResponseDataTrendItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ErrorCategoryTrendsResponseDataTrendItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for ErrorCategoryTrendsResponseDataTrendItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ErrorCategoryTrendsResponseDataTrendItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006808`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ErrorTrendsResponse {
    #[serde(rename = "success")]
    pub success: bool,
    #[serde(rename = "data")]
    pub data: ErrorTrendsResponseData,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ErrorTrendsResponse {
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
impl ErrorTrendsResponse {
    pub fn builder() -> ErrorTrendsResponseBuilder {
        ErrorTrendsResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006808";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ErrorTrendsResponseBuilder {
    success: Option<bool>,
    data: Option<ErrorTrendsResponseData>,
    extensions: Extensions<JsonValue>,
}
impl ErrorTrendsResponseBuilder {
    pub fn success(mut self, value: bool) -> Self {
        self.success = Some(value);
        self
    }
    pub fn data(mut self, value: ErrorTrendsResponseData) -> Self {
        self.data = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ErrorTrendsResponse> {
        Ok(ErrorTrendsResponse {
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
    ) -> crate::Result<ErrorTrendsResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ErrorTrendsResponse::parse(value, mode)
    }
}
impl fmt::Debug for ErrorTrendsResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ErrorTrendsResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ErrorTrendsResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ErrorTrendsResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006811`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ErrorTrendsResponseData {
    #[serde(rename = "summary")]
    pub summary: ErrorTrendsResponseDataSummary,
    #[serde(rename = "trend")]
    pub trend: Vec<GatewayChartRecord>,
    #[serde(rename = "isQuotaExceeded")]
    pub is_quota_exceeded: bool,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ErrorTrendsResponseData {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["summary", "trend", "isQuotaExceeded"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("summary", &self.summary)?;
        map.serialize_entry("trend", &self.trend)?;
        map.serialize_entry("isQuotaExceeded", &self.is_quota_exceeded)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ErrorTrendsResponseData {
    pub fn builder() -> ErrorTrendsResponseDataBuilder {
        ErrorTrendsResponseDataBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006811";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ErrorTrendsResponseDataBuilder {
    summary: Option<ErrorTrendsResponseDataSummary>,
    trend: Option<Vec<GatewayChartRecord>>,
    is_quota_exceeded: Option<bool>,
    extensions: Extensions<JsonValue>,
}
impl ErrorTrendsResponseDataBuilder {
    pub fn summary(mut self, value: ErrorTrendsResponseDataSummary) -> Self {
        self.summary = Some(value);
        self
    }
    pub fn trend(mut self, value: Vec<GatewayChartRecord>) -> Self {
        self.trend = Some(value);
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
    pub fn build(self) -> crate::Result<ErrorTrendsResponseData> {
        Ok(ErrorTrendsResponseData {
            summary: self
                .summary
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            trend: self
                .trend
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
    ) -> crate::Result<ErrorTrendsResponseData> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ErrorTrendsResponseData::parse(value, mode)
    }
}
impl fmt::Debug for ErrorTrendsResponseDataBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ErrorTrendsResponseDataBuilder([REDACTED])")
    }
}
impl fmt::Debug for ErrorTrendsResponseData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ErrorTrendsResponseData([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006813`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ErrorTrendsResponseDataSummary {
    #[serde(rename = "errorPercent")]
    pub error_percent: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ErrorTrendsResponseDataSummary {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["errorPercent"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("errorPercent", &self.error_percent)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ErrorTrendsResponseDataSummary {
    pub fn builder() -> ErrorTrendsResponseDataSummaryBuilder {
        ErrorTrendsResponseDataSummaryBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006813";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ErrorTrendsResponseDataSummaryBuilder {
    error_percent: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl ErrorTrendsResponseDataSummaryBuilder {
    pub fn error_percent(mut self, value: FiniteNumber) -> Self {
        self.error_percent = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ErrorTrendsResponseDataSummary> {
        Ok(ErrorTrendsResponseDataSummary {
            error_percent: self
                .error_percent
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ErrorTrendsResponseDataSummary> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ErrorTrendsResponseDataSummary::parse(value, mode)
    }
}
impl fmt::Debug for ErrorTrendsResponseDataSummaryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ErrorTrendsResponseDataSummaryBuilder([REDACTED])")
    }
}
impl fmt::Debug for ErrorTrendsResponseDataSummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ErrorTrendsResponseDataSummary([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006851`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct FeedbackModelsResponse {
    #[serde(rename = "success")]
    pub success: bool,
    #[serde(rename = "data")]
    pub data: FeedbackModelsResponseData,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for FeedbackModelsResponse {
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
impl FeedbackModelsResponse {
    pub fn builder() -> FeedbackModelsResponseBuilder {
        FeedbackModelsResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006851";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct FeedbackModelsResponseBuilder {
    success: Option<bool>,
    data: Option<FeedbackModelsResponseData>,
    extensions: Extensions<JsonValue>,
}
impl FeedbackModelsResponseBuilder {
    pub fn success(mut self, value: bool) -> Self {
        self.success = Some(value);
        self
    }
    pub fn data(mut self, value: FeedbackModelsResponseData) -> Self {
        self.data = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<FeedbackModelsResponse> {
        Ok(FeedbackModelsResponse {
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
    ) -> crate::Result<FeedbackModelsResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        FeedbackModelsResponse::parse(value, mode)
    }
}
impl fmt::Debug for FeedbackModelsResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FeedbackModelsResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for FeedbackModelsResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FeedbackModelsResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006854`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct FeedbackModelsResponseData {
    #[serde(rename = "records")]
    pub records: Vec<FeedbackModelsResponseDataRecordsItem>,
    #[serde(rename = "isQuotaExceeded")]
    pub is_quota_exceeded: bool,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for FeedbackModelsResponseData {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["records", "isQuotaExceeded"];
        if self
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
        map.serialize_entry("isQuotaExceeded", &self.is_quota_exceeded)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl FeedbackModelsResponseData {
    pub fn builder() -> FeedbackModelsResponseDataBuilder {
        FeedbackModelsResponseDataBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006854";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct FeedbackModelsResponseDataBuilder {
    records: Option<Vec<FeedbackModelsResponseDataRecordsItem>>,
    is_quota_exceeded: Option<bool>,
    extensions: Extensions<JsonValue>,
}
impl FeedbackModelsResponseDataBuilder {
    pub fn records(mut self, value: Vec<FeedbackModelsResponseDataRecordsItem>) -> Self {
        self.records = Some(value);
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
    pub fn build(self) -> crate::Result<FeedbackModelsResponseData> {
        Ok(FeedbackModelsResponseData {
            records: self
                .records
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
    ) -> crate::Result<FeedbackModelsResponseData> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        FeedbackModelsResponseData::parse(value, mode)
    }
}
impl fmt::Debug for FeedbackModelsResponseDataBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FeedbackModelsResponseDataBuilder([REDACTED])")
    }
}
impl fmt::Debug for FeedbackModelsResponseData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FeedbackModelsResponseData([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006857`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct FeedbackModelsResponseDataRecordsItem {
    #[serde(rename = "x")]
    pub x: String,
    #[serde(rename = "y")]
    pub y: FeedbackModelsResponseDataRecordsItemY,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for FeedbackModelsResponseDataRecordsItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["x", "y"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("x", &self.x)?;
        map.serialize_entry("y", &self.y)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl FeedbackModelsResponseDataRecordsItem {
    pub fn builder() -> FeedbackModelsResponseDataRecordsItemBuilder {
        FeedbackModelsResponseDataRecordsItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006857";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct FeedbackModelsResponseDataRecordsItemBuilder {
    x: Option<String>,
    y: Option<FeedbackModelsResponseDataRecordsItemY>,
    extensions: Extensions<JsonValue>,
}
impl FeedbackModelsResponseDataRecordsItemBuilder {
    pub fn x(mut self, value: String) -> Self {
        self.x = Some(value);
        self
    }
    pub fn y(mut self, value: FeedbackModelsResponseDataRecordsItemY) -> Self {
        self.y = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<FeedbackModelsResponseDataRecordsItem> {
        Ok(FeedbackModelsResponseDataRecordsItem {
            x: self
                .x
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            y: self
                .y
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<FeedbackModelsResponseDataRecordsItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        FeedbackModelsResponseDataRecordsItem::parse(value, mode)
    }
}
impl fmt::Debug for FeedbackModelsResponseDataRecordsItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FeedbackModelsResponseDataRecordsItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for FeedbackModelsResponseDataRecordsItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FeedbackModelsResponseDataRecordsItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006860`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct FeedbackModelsResponseDataRecordsItemY {
    #[serde(rename = "avgWeightedFeedback")]
    pub avg_weighted_feedback: FiniteNumber,
    #[serde(rename = "feedbackCount")]
    pub feedback_count: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for FeedbackModelsResponseDataRecordsItemY {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["avgWeightedFeedback", "feedbackCount"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("avgWeightedFeedback", &self.avg_weighted_feedback)?;
        map.serialize_entry("feedbackCount", &self.feedback_count)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl FeedbackModelsResponseDataRecordsItemY {
    pub fn builder() -> FeedbackModelsResponseDataRecordsItemYBuilder {
        FeedbackModelsResponseDataRecordsItemYBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006860";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct FeedbackModelsResponseDataRecordsItemYBuilder {
    avg_weighted_feedback: Option<FiniteNumber>,
    feedback_count: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl FeedbackModelsResponseDataRecordsItemYBuilder {
    pub fn avg_weighted_feedback(mut self, value: FiniteNumber) -> Self {
        self.avg_weighted_feedback = Some(value);
        self
    }
    pub fn feedback_count(mut self, value: FiniteNumber) -> Self {
        self.feedback_count = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<FeedbackModelsResponseDataRecordsItemY> {
        Ok(FeedbackModelsResponseDataRecordsItemY {
            avg_weighted_feedback: self
                .avg_weighted_feedback
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            feedback_count: self
                .feedback_count
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<FeedbackModelsResponseDataRecordsItemY> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        FeedbackModelsResponseDataRecordsItemY::parse(value, mode)
    }
}
impl fmt::Debug for FeedbackModelsResponseDataRecordsItemYBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FeedbackModelsResponseDataRecordsItemYBuilder([REDACTED])")
    }
}
impl fmt::Debug for FeedbackModelsResponseDataRecordsItemY {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FeedbackModelsResponseDataRecordsItemY([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006839`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct FeedbackScoreDistributionResponse {
    #[serde(rename = "success")]
    pub success: bool,
    #[serde(rename = "data")]
    pub data: FeedbackScoreDistributionResponseData,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for FeedbackScoreDistributionResponse {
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
impl FeedbackScoreDistributionResponse {
    pub fn builder() -> FeedbackScoreDistributionResponseBuilder {
        FeedbackScoreDistributionResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006839";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct FeedbackScoreDistributionResponseBuilder {
    success: Option<bool>,
    data: Option<FeedbackScoreDistributionResponseData>,
    extensions: Extensions<JsonValue>,
}
impl FeedbackScoreDistributionResponseBuilder {
    pub fn success(mut self, value: bool) -> Self {
        self.success = Some(value);
        self
    }
    pub fn data(mut self, value: FeedbackScoreDistributionResponseData) -> Self {
        self.data = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<FeedbackScoreDistributionResponse> {
        Ok(FeedbackScoreDistributionResponse {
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
    ) -> crate::Result<FeedbackScoreDistributionResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        FeedbackScoreDistributionResponse::parse(value, mode)
    }
}
impl fmt::Debug for FeedbackScoreDistributionResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FeedbackScoreDistributionResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for FeedbackScoreDistributionResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FeedbackScoreDistributionResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006842`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct FeedbackScoreDistributionResponseData {
    #[serde(rename = "records")]
    pub records: Vec<FeedbackScoreDistributionResponseDataRecordsItem>,
    #[serde(rename = "total")]
    pub total: Nullable<FiniteNumber>,
    #[serde(rename = "isQuotaExceeded")]
    pub is_quota_exceeded: bool,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for FeedbackScoreDistributionResponseData {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["records", "total", "isQuotaExceeded"];
        if self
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
        map.serialize_entry("isQuotaExceeded", &self.is_quota_exceeded)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl FeedbackScoreDistributionResponseData {
    pub fn builder() -> FeedbackScoreDistributionResponseDataBuilder {
        FeedbackScoreDistributionResponseDataBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006842";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct FeedbackScoreDistributionResponseDataBuilder {
    records: Option<Vec<FeedbackScoreDistributionResponseDataRecordsItem>>,
    total: Option<Nullable<FiniteNumber>>,
    is_quota_exceeded: Option<bool>,
    extensions: Extensions<JsonValue>,
}
impl FeedbackScoreDistributionResponseDataBuilder {
    pub fn records(mut self, value: Vec<FeedbackScoreDistributionResponseDataRecordsItem>) -> Self {
        self.records = Some(value);
        self
    }
    pub fn total(mut self, value: Nullable<FiniteNumber>) -> Self {
        self.total = Some(value);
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
    pub fn build(self) -> crate::Result<FeedbackScoreDistributionResponseData> {
        Ok(FeedbackScoreDistributionResponseData {
            records: self
                .records
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total: self
                .total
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
    ) -> crate::Result<FeedbackScoreDistributionResponseData> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        FeedbackScoreDistributionResponseData::parse(value, mode)
    }
}
impl fmt::Debug for FeedbackScoreDistributionResponseDataBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FeedbackScoreDistributionResponseDataBuilder([REDACTED])")
    }
}
impl fmt::Debug for FeedbackScoreDistributionResponseData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FeedbackScoreDistributionResponseData([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006845`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct FeedbackScoreDistributionResponseDataRecordsItem {
    #[serde(rename = "x")]
    pub x: FiniteNumber,
    #[serde(rename = "y")]
    pub y: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for FeedbackScoreDistributionResponseDataRecordsItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["x", "y"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("x", &self.x)?;
        map.serialize_entry("y", &self.y)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl FeedbackScoreDistributionResponseDataRecordsItem {
    pub fn builder() -> FeedbackScoreDistributionResponseDataRecordsItemBuilder {
        FeedbackScoreDistributionResponseDataRecordsItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006845";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct FeedbackScoreDistributionResponseDataRecordsItemBuilder {
    x: Option<FiniteNumber>,
    y: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl FeedbackScoreDistributionResponseDataRecordsItemBuilder {
    pub fn x(mut self, value: FiniteNumber) -> Self {
        self.x = Some(value);
        self
    }
    pub fn y(mut self, value: FiniteNumber) -> Self {
        self.y = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<FeedbackScoreDistributionResponseDataRecordsItem> {
        Ok(FeedbackScoreDistributionResponseDataRecordsItem {
            x: self
                .x
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            y: self
                .y
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<FeedbackScoreDistributionResponseDataRecordsItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        FeedbackScoreDistributionResponseDataRecordsItem::parse(value, mode)
    }
}
impl fmt::Debug for FeedbackScoreDistributionResponseDataRecordsItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FeedbackScoreDistributionResponseDataRecordsItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for FeedbackScoreDistributionResponseDataRecordsItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FeedbackScoreDistributionResponseDataRecordsItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000404`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayAcuvityScanParameters {
    #[serde(rename = "prompt_injection", default)]
    pub prompt_injection: Optional<bool>,
    #[serde(rename = "prompt_injection_threshold", default)]
    pub prompt_injection_threshold: Optional<FiniteNumber>,
    #[serde(rename = "toxic", default)]
    pub toxic: Optional<bool>,
    #[serde(rename = "toxic_threshold", default)]
    pub toxic_threshold: Optional<FiniteNumber>,
    #[serde(rename = "jail_break", default)]
    pub jail_break: Optional<bool>,
    #[serde(rename = "jail_break_threshold", default)]
    pub jail_break_threshold: Optional<FiniteNumber>,
    #[serde(rename = "malicious_url", default)]
    pub malicious_url: Optional<bool>,
    #[serde(rename = "malicious_url_threshold", default)]
    pub malicious_url_threshold: Optional<FiniteNumber>,
    #[serde(rename = "biased", default)]
    pub biased: Optional<bool>,
    #[serde(rename = "biased_threshold", default)]
    pub biased_threshold: Optional<FiniteNumber>,
    #[serde(rename = "harmful", default)]
    pub harmful: Optional<bool>,
    #[serde(rename = "harmful_threshold", default)]
    pub harmful_threshold: Optional<FiniteNumber>,
    #[serde(rename = "language", default)]
    pub language: Optional<bool>,
    #[serde(rename = "language_values", default)]
    pub language_values: Optional<String>,
    #[serde(rename = "pii", default)]
    pub pii: Optional<bool>,
    #[serde(rename = "pii_redact", default)]
    pub pii_redact: Optional<bool>,
    #[serde(rename = "pii_categories", default)]
    pub pii_categories: Optional<Vec<String>>,
    #[serde(rename = "secrets", default)]
    pub secrets: Optional<bool>,
    #[serde(rename = "secrets_redact", default)]
    pub secrets_redact: Optional<bool>,
    #[serde(rename = "secrets_categories", default)]
    pub secrets_categories: Optional<Vec<String>>,
    #[serde(rename = "timeout", default)]
    pub timeout: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayAcuvityScanParameters {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "prompt_injection",
            "prompt_injection_threshold",
            "toxic",
            "toxic_threshold",
            "jail_break",
            "jail_break_threshold",
            "malicious_url",
            "malicious_url_threshold",
            "biased",
            "biased_threshold",
            "harmful",
            "harmful_threshold",
            "language",
            "language_values",
            "pii",
            "pii_redact",
            "pii_categories",
            "secrets",
            "secrets_redact",
            "secrets_categories",
            "timeout",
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
        if !self.prompt_injection.is_unset() {
            map.serialize_entry("prompt_injection", &self.prompt_injection)?;
        }
        if !self.prompt_injection_threshold.is_unset() {
            map.serialize_entry(
                "prompt_injection_threshold",
                &self.prompt_injection_threshold,
            )?;
        }
        if !self.toxic.is_unset() {
            map.serialize_entry("toxic", &self.toxic)?;
        }
        if !self.toxic_threshold.is_unset() {
            map.serialize_entry("toxic_threshold", &self.toxic_threshold)?;
        }
        if !self.jail_break.is_unset() {
            map.serialize_entry("jail_break", &self.jail_break)?;
        }
        if !self.jail_break_threshold.is_unset() {
            map.serialize_entry("jail_break_threshold", &self.jail_break_threshold)?;
        }
        if !self.malicious_url.is_unset() {
            map.serialize_entry("malicious_url", &self.malicious_url)?;
        }
        if !self.malicious_url_threshold.is_unset() {
            map.serialize_entry("malicious_url_threshold", &self.malicious_url_threshold)?;
        }
        if !self.biased.is_unset() {
            map.serialize_entry("biased", &self.biased)?;
        }
        if !self.biased_threshold.is_unset() {
            map.serialize_entry("biased_threshold", &self.biased_threshold)?;
        }
        if !self.harmful.is_unset() {
            map.serialize_entry("harmful", &self.harmful)?;
        }
        if !self.harmful_threshold.is_unset() {
            map.serialize_entry("harmful_threshold", &self.harmful_threshold)?;
        }
        if !self.language.is_unset() {
            map.serialize_entry("language", &self.language)?;
        }
        if !self.language_values.is_unset() {
            map.serialize_entry("language_values", &self.language_values)?;
        }
        if !self.pii.is_unset() {
            map.serialize_entry("pii", &self.pii)?;
        }
        if !self.pii_redact.is_unset() {
            map.serialize_entry("pii_redact", &self.pii_redact)?;
        }
        if !self.pii_categories.is_unset() {
            map.serialize_entry("pii_categories", &self.pii_categories)?;
        }
        if !self.secrets.is_unset() {
            map.serialize_entry("secrets", &self.secrets)?;
        }
        if !self.secrets_redact.is_unset() {
            map.serialize_entry("secrets_redact", &self.secrets_redact)?;
        }
        if !self.secrets_categories.is_unset() {
            map.serialize_entry("secrets_categories", &self.secrets_categories)?;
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
impl GatewayAcuvityScanParameters {
    pub fn builder() -> GatewayAcuvityScanParametersBuilder {
        GatewayAcuvityScanParametersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000404";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayAcuvityScanParametersBuilder {
    prompt_injection: Optional<bool>,
    prompt_injection_threshold: Optional<FiniteNumber>,
    toxic: Optional<bool>,
    toxic_threshold: Optional<FiniteNumber>,
    jail_break: Optional<bool>,
    jail_break_threshold: Optional<FiniteNumber>,
    malicious_url: Optional<bool>,
    malicious_url_threshold: Optional<FiniteNumber>,
    biased: Optional<bool>,
    biased_threshold: Optional<FiniteNumber>,
    harmful: Optional<bool>,
    harmful_threshold: Optional<FiniteNumber>,
    language: Optional<bool>,
    language_values: Optional<String>,
    pii: Optional<bool>,
    pii_redact: Optional<bool>,
    pii_categories: Optional<Vec<String>>,
    secrets: Optional<bool>,
    secrets_redact: Optional<bool>,
    secrets_categories: Optional<Vec<String>>,
    timeout: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayAcuvityScanParametersBuilder {
    pub fn prompt_injection(mut self, value: Optional<bool>) -> Self {
        self.prompt_injection = value;
        self
    }
    pub fn prompt_injection_threshold(mut self, value: Optional<FiniteNumber>) -> Self {
        self.prompt_injection_threshold = value;
        self
    }
    pub fn toxic(mut self, value: Optional<bool>) -> Self {
        self.toxic = value;
        self
    }
    pub fn toxic_threshold(mut self, value: Optional<FiniteNumber>) -> Self {
        self.toxic_threshold = value;
        self
    }
    pub fn jail_break(mut self, value: Optional<bool>) -> Self {
        self.jail_break = value;
        self
    }
    pub fn jail_break_threshold(mut self, value: Optional<FiniteNumber>) -> Self {
        self.jail_break_threshold = value;
        self
    }
    pub fn malicious_url(mut self, value: Optional<bool>) -> Self {
        self.malicious_url = value;
        self
    }
    pub fn malicious_url_threshold(mut self, value: Optional<FiniteNumber>) -> Self {
        self.malicious_url_threshold = value;
        self
    }
    pub fn biased(mut self, value: Optional<bool>) -> Self {
        self.biased = value;
        self
    }
    pub fn biased_threshold(mut self, value: Optional<FiniteNumber>) -> Self {
        self.biased_threshold = value;
        self
    }
    pub fn harmful(mut self, value: Optional<bool>) -> Self {
        self.harmful = value;
        self
    }
    pub fn harmful_threshold(mut self, value: Optional<FiniteNumber>) -> Self {
        self.harmful_threshold = value;
        self
    }
    pub fn language(mut self, value: Optional<bool>) -> Self {
        self.language = value;
        self
    }
    pub fn language_values(mut self, value: Optional<String>) -> Self {
        self.language_values = value;
        self
    }
    pub fn pii(mut self, value: Optional<bool>) -> Self {
        self.pii = value;
        self
    }
    pub fn pii_redact(mut self, value: Optional<bool>) -> Self {
        self.pii_redact = value;
        self
    }
    pub fn pii_categories(mut self, value: Optional<Vec<String>>) -> Self {
        self.pii_categories = value;
        self
    }
    pub fn secrets(mut self, value: Optional<bool>) -> Self {
        self.secrets = value;
        self
    }
    pub fn secrets_redact(mut self, value: Optional<bool>) -> Self {
        self.secrets_redact = value;
        self
    }
    pub fn secrets_categories(mut self, value: Optional<Vec<String>>) -> Self {
        self.secrets_categories = value;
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
    pub fn build(self) -> crate::Result<GatewayAcuvityScanParameters> {
        Ok(GatewayAcuvityScanParameters {
            prompt_injection: self.prompt_injection,
            prompt_injection_threshold: self.prompt_injection_threshold,
            toxic: self.toxic,
            toxic_threshold: self.toxic_threshold,
            jail_break: self.jail_break,
            jail_break_threshold: self.jail_break_threshold,
            malicious_url: self.malicious_url,
            malicious_url_threshold: self.malicious_url_threshold,
            biased: self.biased,
            biased_threshold: self.biased_threshold,
            harmful: self.harmful,
            harmful_threshold: self.harmful_threshold,
            language: self.language,
            language_values: self.language_values,
            pii: self.pii,
            pii_redact: self.pii_redact,
            pii_categories: self.pii_categories,
            secrets: self.secrets,
            secrets_redact: self.secrets_redact,
            secrets_categories: self.secrets_categories,
            timeout: self.timeout,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayAcuvityScanParameters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayAcuvityScanParameters::parse(value, mode)
    }
}
impl fmt::Debug for GatewayAcuvityScanParametersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAcuvityScanParametersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayAcuvityScanParameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAcuvityScanParameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000513`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayAdminGuardrail {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "slug")]
    pub slug: String,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "last_updated_at")]
    pub last_updated_at: String,
    #[serde(rename = "owner_id")]
    pub owner_id: String,
    #[serde(rename = "target", default)]
    pub target: Optional<GatewayAdminGuardrailDetailTarget>,
    #[serde(rename = "organisation_id", default)]
    pub organisation_id: Optional<String>,
    #[serde(rename = "workspace_id", default)]
    pub workspace_id: Patch<String>,
    #[serde(rename = "status", default)]
    pub status: Optional<GatewayAdminGuardrailDetailStatus>,
    #[serde(rename = "updated_by", default)]
    pub updated_by: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayAdminGuardrail {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "name",
            "slug",
            "created_at",
            "last_updated_at",
            "owner_id",
            "target",
            "organisation_id",
            "workspace_id",
            "status",
            "updated_by",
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
        map.serialize_entry("slug", &self.slug)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("last_updated_at", &self.last_updated_at)?;
        map.serialize_entry("owner_id", &self.owner_id)?;
        if !self.target.is_unset() {
            map.serialize_entry("target", &self.target)?;
        }
        if !self.organisation_id.is_unset() {
            map.serialize_entry("organisation_id", &self.organisation_id)?;
        }
        if !self.workspace_id.is_unset() {
            map.serialize_entry("workspace_id", &self.workspace_id)?;
        }
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        if !self.updated_by.is_unset() {
            map.serialize_entry("updated_by", &self.updated_by)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayAdminGuardrail {
    pub fn builder() -> GatewayAdminGuardrailBuilder {
        GatewayAdminGuardrailBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000513";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayAdminGuardrailBuilder {
    id: Option<String>,
    name: Option<String>,
    slug: Option<String>,
    created_at: Option<String>,
    last_updated_at: Option<String>,
    owner_id: Option<String>,
    target: Optional<GatewayAdminGuardrailDetailTarget>,
    organisation_id: Optional<String>,
    workspace_id: Patch<String>,
    status: Optional<GatewayAdminGuardrailDetailStatus>,
    updated_by: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayAdminGuardrailBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn slug(mut self, value: String) -> Self {
        self.slug = Some(value);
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
    pub fn owner_id(mut self, value: String) -> Self {
        self.owner_id = Some(value);
        self
    }
    pub fn target(mut self, value: Optional<GatewayAdminGuardrailDetailTarget>) -> Self {
        self.target = value;
        self
    }
    pub fn organisation_id(mut self, value: Optional<String>) -> Self {
        self.organisation_id = value;
        self
    }
    pub fn workspace_id(mut self, value: Patch<String>) -> Self {
        self.workspace_id = value;
        self
    }
    pub fn status(mut self, value: Optional<GatewayAdminGuardrailDetailStatus>) -> Self {
        self.status = value;
        self
    }
    pub fn updated_by(mut self, value: Patch<String>) -> Self {
        self.updated_by = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayAdminGuardrail> {
        Ok(GatewayAdminGuardrail {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            slug: self
                .slug
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            last_updated_at: self
                .last_updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            owner_id: self
                .owner_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            target: self.target,
            organisation_id: self.organisation_id,
            workspace_id: self.workspace_id,
            status: self.status,
            updated_by: self.updated_by,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayAdminGuardrail> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayAdminGuardrail::parse(value, mode)
    }
}
impl fmt::Debug for GatewayAdminGuardrailBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAdminGuardrailBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayAdminGuardrail {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAdminGuardrail([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000208`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayAdminGuardrailCreateRequest {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "target", default)]
    pub target: Optional<GatewayAdminGuardrailCreateRequestTarget>,
    #[serde(rename = "workspace_id", default)]
    pub workspace_id: Optional<String>,
    #[serde(rename = "organisation_id", default)]
    pub organisation_id: Optional<String>,
    #[serde(rename = "checks", default)]
    pub checks: Optional<Vec<GatewayGuardrailCheck>>,
    #[serde(rename = "actions", default)]
    pub actions: Optional<GatewayGuardrailActions>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayAdminGuardrailCreateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "name",
            "target",
            "workspace_id",
            "organisation_id",
            "checks",
            "actions",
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
        if !self.target.is_unset() {
            map.serialize_entry("target", &self.target)?;
        }
        if !self.workspace_id.is_unset() {
            map.serialize_entry("workspace_id", &self.workspace_id)?;
        }
        if !self.organisation_id.is_unset() {
            map.serialize_entry("organisation_id", &self.organisation_id)?;
        }
        if !self.checks.is_unset() {
            map.serialize_entry("checks", &self.checks)?;
        }
        if !self.actions.is_unset() {
            map.serialize_entry("actions", &self.actions)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayAdminGuardrailCreateRequest {
    pub fn builder() -> GatewayAdminGuardrailCreateRequestBuilder {
        GatewayAdminGuardrailCreateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000208";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayAdminGuardrailCreateRequestBuilder {
    name: Option<String>,
    target: Optional<GatewayAdminGuardrailCreateRequestTarget>,
    workspace_id: Optional<String>,
    organisation_id: Optional<String>,
    checks: Optional<Vec<GatewayGuardrailCheck>>,
    actions: Optional<GatewayGuardrailActions>,
    extensions: Extensions<JsonValue>,
}
impl GatewayAdminGuardrailCreateRequestBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn target(mut self, value: Optional<GatewayAdminGuardrailCreateRequestTarget>) -> Self {
        self.target = value;
        self
    }
    pub fn workspace_id(mut self, value: Optional<String>) -> Self {
        self.workspace_id = value;
        self
    }
    pub fn organisation_id(mut self, value: Optional<String>) -> Self {
        self.organisation_id = value;
        self
    }
    pub fn checks(mut self, value: Optional<Vec<GatewayGuardrailCheck>>) -> Self {
        self.checks = value;
        self
    }
    pub fn actions(mut self, value: Optional<GatewayGuardrailActions>) -> Self {
        self.actions = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayAdminGuardrailCreateRequest> {
        Ok(GatewayAdminGuardrailCreateRequest {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            target: self.target,
            workspace_id: self.workspace_id,
            organisation_id: self.organisation_id,
            checks: self.checks,
            actions: self.actions,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayAdminGuardrailCreateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayAdminGuardrailCreateRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayAdminGuardrailCreateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAdminGuardrailCreateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayAdminGuardrailCreateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAdminGuardrailCreateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000212`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayAdminGuardrailCreateRequestTarget {
    Llm,
    McpTools,
    Unknown(String),
}
impl GatewayAdminGuardrailCreateRequestTarget {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Llm => "llm",
            Self::McpTools => "mcp_tools",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayAdminGuardrailCreateRequestTarget {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayAdminGuardrailCreateRequestTarget {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "llm" => Self::Llm,
            "mcp_tools" => Self::McpTools,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayAdminGuardrailCreateRequestTarget {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAdminGuardrailCreateRequestTarget([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000554`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayAdminGuardrailCreateResponse {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "slug")]
    pub slug: String,
    #[serde(rename = "version_id")]
    pub version_id: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayAdminGuardrailCreateResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "slug", "version_id"];
        if self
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
        map.serialize_entry("version_id", &self.version_id)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayAdminGuardrailCreateResponse {
    pub fn builder() -> GatewayAdminGuardrailCreateResponseBuilder {
        GatewayAdminGuardrailCreateResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000554";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayAdminGuardrailCreateResponseBuilder {
    id: Option<String>,
    slug: Option<String>,
    version_id: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayAdminGuardrailCreateResponseBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn slug(mut self, value: String) -> Self {
        self.slug = Some(value);
        self
    }
    pub fn version_id(mut self, value: String) -> Self {
        self.version_id = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayAdminGuardrailCreateResponse> {
        Ok(GatewayAdminGuardrailCreateResponse {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            slug: self
                .slug
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            version_id: self
                .version_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayAdminGuardrailCreateResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayAdminGuardrailCreateResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayAdminGuardrailCreateResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAdminGuardrailCreateResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayAdminGuardrailCreateResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAdminGuardrailCreateResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000537`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayAdminGuardrailDetail {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "slug")]
    pub slug: String,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "last_updated_at")]
    pub last_updated_at: String,
    #[serde(rename = "owner_id")]
    pub owner_id: String,
    #[serde(rename = "target", default)]
    pub target: Optional<GatewayAdminGuardrailDetailTarget>,
    #[serde(rename = "organisation_id", default)]
    pub organisation_id: Optional<String>,
    #[serde(rename = "workspace_id", default)]
    pub workspace_id: Patch<String>,
    #[serde(rename = "status", default)]
    pub status: Optional<GatewayAdminGuardrailDetailStatus>,
    #[serde(rename = "updated_by", default)]
    pub updated_by: Patch<String>,
    #[serde(rename = "checks", default)]
    pub checks: Optional<Vec<GatewayAdminGuardrailDetailChecksItem>>,
    #[serde(rename = "actions", default)]
    pub actions: Optional<GatewayAdminGuardrailDetailActions>,
    #[serde(rename = "mcp_server_mappings", default)]
    pub mcp_server_mappings: Optional<Vec<GatewayMcpServerMapping>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayAdminGuardrailDetail {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "name",
            "slug",
            "created_at",
            "last_updated_at",
            "owner_id",
            "target",
            "organisation_id",
            "workspace_id",
            "status",
            "updated_by",
            "checks",
            "actions",
            "mcp_server_mappings",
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
        map.serialize_entry("slug", &self.slug)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("last_updated_at", &self.last_updated_at)?;
        map.serialize_entry("owner_id", &self.owner_id)?;
        if !self.target.is_unset() {
            map.serialize_entry("target", &self.target)?;
        }
        if !self.organisation_id.is_unset() {
            map.serialize_entry("organisation_id", &self.organisation_id)?;
        }
        if !self.workspace_id.is_unset() {
            map.serialize_entry("workspace_id", &self.workspace_id)?;
        }
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        if !self.updated_by.is_unset() {
            map.serialize_entry("updated_by", &self.updated_by)?;
        }
        if !self.checks.is_unset() {
            map.serialize_entry("checks", &self.checks)?;
        }
        if !self.actions.is_unset() {
            map.serialize_entry("actions", &self.actions)?;
        }
        if !self.mcp_server_mappings.is_unset() {
            map.serialize_entry("mcp_server_mappings", &self.mcp_server_mappings)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayAdminGuardrailDetail {
    pub fn builder() -> GatewayAdminGuardrailDetailBuilder {
        GatewayAdminGuardrailDetailBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000537";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayAdminGuardrailDetailBuilder {
    id: Option<String>,
    name: Option<String>,
    slug: Option<String>,
    created_at: Option<String>,
    last_updated_at: Option<String>,
    owner_id: Option<String>,
    target: Optional<GatewayAdminGuardrailDetailTarget>,
    organisation_id: Optional<String>,
    workspace_id: Patch<String>,
    status: Optional<GatewayAdminGuardrailDetailStatus>,
    updated_by: Patch<String>,
    checks: Optional<Vec<GatewayAdminGuardrailDetailChecksItem>>,
    actions: Optional<GatewayAdminGuardrailDetailActions>,
    mcp_server_mappings: Optional<Vec<GatewayMcpServerMapping>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayAdminGuardrailDetailBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn slug(mut self, value: String) -> Self {
        self.slug = Some(value);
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
    pub fn owner_id(mut self, value: String) -> Self {
        self.owner_id = Some(value);
        self
    }
    pub fn target(mut self, value: Optional<GatewayAdminGuardrailDetailTarget>) -> Self {
        self.target = value;
        self
    }
    pub fn organisation_id(mut self, value: Optional<String>) -> Self {
        self.organisation_id = value;
        self
    }
    pub fn workspace_id(mut self, value: Patch<String>) -> Self {
        self.workspace_id = value;
        self
    }
    pub fn status(mut self, value: Optional<GatewayAdminGuardrailDetailStatus>) -> Self {
        self.status = value;
        self
    }
    pub fn updated_by(mut self, value: Patch<String>) -> Self {
        self.updated_by = value;
        self
    }
    pub fn checks(mut self, value: Optional<Vec<GatewayAdminGuardrailDetailChecksItem>>) -> Self {
        self.checks = value;
        self
    }
    pub fn actions(mut self, value: Optional<GatewayAdminGuardrailDetailActions>) -> Self {
        self.actions = value;
        self
    }
    pub fn mcp_server_mappings(mut self, value: Optional<Vec<GatewayMcpServerMapping>>) -> Self {
        self.mcp_server_mappings = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayAdminGuardrailDetail> {
        Ok(GatewayAdminGuardrailDetail {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            slug: self
                .slug
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            last_updated_at: self
                .last_updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            owner_id: self
                .owner_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            target: self.target,
            organisation_id: self.organisation_id,
            workspace_id: self.workspace_id,
            status: self.status,
            updated_by: self.updated_by,
            checks: self.checks,
            actions: self.actions,
            mcp_server_mappings: self.mcp_server_mappings,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayAdminGuardrailDetail> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayAdminGuardrailDetail::parse(value, mode)
    }
}
impl fmt::Debug for GatewayAdminGuardrailDetailBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAdminGuardrailDetailBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayAdminGuardrailDetail {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAdminGuardrailDetail([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000490`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayAdminGuardrailDetailActions {
    #[serde(rename = "deny", default)]
    pub deny: Optional<bool>,
    #[serde(rename = "async", default)]
    pub r#async: Optional<bool>,
    #[serde(rename = "on_success", default)]
    pub on_success: Optional<GatewayGuardrailActionsOnSuccess>,
    #[serde(rename = "on_fail", default)]
    pub on_fail: Optional<GatewayGuardrailActionsOnSuccess>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayAdminGuardrailDetailActions {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["deny", "async", "on_success", "on_fail"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.deny.is_unset() {
            map.serialize_entry("deny", &self.deny)?;
        }
        if !self.r#async.is_unset() {
            map.serialize_entry("async", &self.r#async)?;
        }
        if !self.on_success.is_unset() {
            map.serialize_entry("on_success", &self.on_success)?;
        }
        if !self.on_fail.is_unset() {
            map.serialize_entry("on_fail", &self.on_fail)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayAdminGuardrailDetailActions {
    pub fn builder() -> GatewayAdminGuardrailDetailActionsBuilder {
        GatewayAdminGuardrailDetailActionsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000490";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayAdminGuardrailDetailActionsBuilder {
    deny: Optional<bool>,
    r#async: Optional<bool>,
    on_success: Optional<GatewayGuardrailActionsOnSuccess>,
    on_fail: Optional<GatewayGuardrailActionsOnSuccess>,
    extensions: Extensions<JsonValue>,
}
impl GatewayAdminGuardrailDetailActionsBuilder {
    pub fn deny(mut self, value: Optional<bool>) -> Self {
        self.deny = value;
        self
    }
    pub fn r#async(mut self, value: Optional<bool>) -> Self {
        self.r#async = value;
        self
    }
    pub fn on_success(mut self, value: Optional<GatewayGuardrailActionsOnSuccess>) -> Self {
        self.on_success = value;
        self
    }
    pub fn on_fail(mut self, value: Optional<GatewayGuardrailActionsOnSuccess>) -> Self {
        self.on_fail = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayAdminGuardrailDetailActions> {
        Ok(GatewayAdminGuardrailDetailActions {
            deny: self.deny,
            r#async: self.r#async,
            on_success: self.on_success,
            on_fail: self.on_fail,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayAdminGuardrailDetailActions> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayAdminGuardrailDetailActions::parse(value, mode)
    }
}
impl fmt::Debug for GatewayAdminGuardrailDetailActionsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAdminGuardrailDetailActionsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayAdminGuardrailDetailActions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAdminGuardrailDetailActions([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000540`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayAdminGuardrailDetailChecksItem {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "parameters", default)]
    pub parameters: Optional<GatewayGuardrailCheckParameters>,
    #[serde(rename = "is_enabled", default)]
    pub is_enabled: Optional<bool>,
    #[serde(rename = "name", default)]
    pub name: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayAdminGuardrailDetailChecksItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "parameters", "is_enabled", "name"];
        if self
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
        if !self.parameters.is_unset() {
            map.serialize_entry("parameters", &self.parameters)?;
        }
        if !self.is_enabled.is_unset() {
            map.serialize_entry("is_enabled", &self.is_enabled)?;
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
impl GatewayAdminGuardrailDetailChecksItem {
    pub fn builder() -> GatewayAdminGuardrailDetailChecksItemBuilder {
        GatewayAdminGuardrailDetailChecksItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000540";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayAdminGuardrailDetailChecksItemBuilder {
    id: Option<String>,
    parameters: Optional<GatewayGuardrailCheckParameters>,
    is_enabled: Optional<bool>,
    name: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayAdminGuardrailDetailChecksItemBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn parameters(mut self, value: Optional<GatewayGuardrailCheckParameters>) -> Self {
        self.parameters = value;
        self
    }
    pub fn is_enabled(mut self, value: Optional<bool>) -> Self {
        self.is_enabled = value;
        self
    }
    pub fn name(mut self, value: Optional<String>) -> Self {
        self.name = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayAdminGuardrailDetailChecksItem> {
        Ok(GatewayAdminGuardrailDetailChecksItem {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            parameters: self.parameters,
            is_enabled: self.is_enabled,
            name: self.name,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayAdminGuardrailDetailChecksItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayAdminGuardrailDetailChecksItem::parse(value, mode)
    }
}
impl fmt::Debug for GatewayAdminGuardrailDetailChecksItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAdminGuardrailDetailChecksItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayAdminGuardrailDetailChecksItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAdminGuardrailDetailChecksItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000529`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayAdminGuardrailDetailStatus {
    Active,
    Archived,
    Unknown(String),
}
impl GatewayAdminGuardrailDetailStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Active => "active",
            Self::Archived => "archived",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayAdminGuardrailDetailStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayAdminGuardrailDetailStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "active" => Self::Active,
            "archived" => Self::Archived,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayAdminGuardrailDetailStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAdminGuardrailDetailStatus([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000522`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayAdminGuardrailDetailTarget {
    Llm,
    McpTools,
    Unknown(String),
}
impl GatewayAdminGuardrailDetailTarget {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Llm => "llm",
            Self::McpTools => "mcp_tools",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayAdminGuardrailDetailTarget {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayAdminGuardrailDetailTarget {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "llm" => Self::Llm,
            "mcp_tools" => Self::McpTools,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayAdminGuardrailDetailTarget {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAdminGuardrailDetailTarget([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000505`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayAdminGuardrailListOptions {
    #[serde(rename = "workspaceId", default)]
    pub workspace_id: Optional<String>,
    #[serde(rename = "pageSize", default)]
    pub page_size: Optional<FiniteNumber>,
    #[serde(rename = "currentPage", default)]
    pub current_page: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayAdminGuardrailListOptions {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["workspaceId", "pageSize", "currentPage"];
        if self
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
            map.serialize_entry("workspaceId", &self.workspace_id)?;
        }
        if !self.page_size.is_unset() {
            map.serialize_entry("pageSize", &self.page_size)?;
        }
        if !self.current_page.is_unset() {
            map.serialize_entry("currentPage", &self.current_page)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayAdminGuardrailListOptions {
    pub fn builder() -> GatewayAdminGuardrailListOptionsBuilder {
        GatewayAdminGuardrailListOptionsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000505";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayAdminGuardrailListOptionsBuilder {
    workspace_id: Optional<String>,
    page_size: Optional<FiniteNumber>,
    current_page: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayAdminGuardrailListOptionsBuilder {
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
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayAdminGuardrailListOptions> {
        Ok(GatewayAdminGuardrailListOptions {
            workspace_id: self.workspace_id,
            page_size: self.page_size,
            current_page: self.current_page,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayAdminGuardrailListOptions> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayAdminGuardrailListOptions::parse(value, mode)
    }
}
impl fmt::Debug for GatewayAdminGuardrailListOptionsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAdminGuardrailListOptionsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayAdminGuardrailListOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAdminGuardrailListOptions([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000533`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayAdminGuardrailListResponse {
    #[serde(rename = "data")]
    pub data: Vec<GatewayAdminGuardrail>,
    #[serde(rename = "total")]
    pub total: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayAdminGuardrailListResponse {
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
        map.serialize_entry("data", &self.data)?;
        map.serialize_entry("total", &self.total)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayAdminGuardrailListResponse {
    pub fn builder() -> GatewayAdminGuardrailListResponseBuilder {
        GatewayAdminGuardrailListResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000533";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayAdminGuardrailListResponseBuilder {
    data: Option<Vec<GatewayAdminGuardrail>>,
    total: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayAdminGuardrailListResponseBuilder {
    pub fn data(mut self, value: Vec<GatewayAdminGuardrail>) -> Self {
        self.data = Some(value);
        self
    }
    pub fn total(mut self, value: FiniteNumber) -> Self {
        self.total = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayAdminGuardrailListResponse> {
        Ok(GatewayAdminGuardrailListResponse {
            data: self
                .data
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total: self
                .total
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayAdminGuardrailListResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayAdminGuardrailListResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayAdminGuardrailListResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAdminGuardrailListResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayAdminGuardrailListResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAdminGuardrailListResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000565`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayAdminGuardrailMcpMappingRequest {
    #[serde(rename = "run_on", default)]
    pub run_on: Optional<Vec<GatewayAdminGuardrailMcpMappingRequestRunOnItem>>,
    #[serde(rename = "mcp_integration_capability_ids", default)]
    pub mcp_integration_capability_ids: Optional<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayAdminGuardrailMcpMappingRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["run_on", "mcp_integration_capability_ids"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.run_on.is_unset() {
            map.serialize_entry("run_on", &self.run_on)?;
        }
        if !self.mcp_integration_capability_ids.is_unset() {
            map.serialize_entry(
                "mcp_integration_capability_ids",
                &self.mcp_integration_capability_ids,
            )?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayAdminGuardrailMcpMappingRequest {
    pub fn builder() -> GatewayAdminGuardrailMcpMappingRequestBuilder {
        GatewayAdminGuardrailMcpMappingRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000565";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayAdminGuardrailMcpMappingRequestBuilder {
    run_on: Optional<Vec<GatewayAdminGuardrailMcpMappingRequestRunOnItem>>,
    mcp_integration_capability_ids: Optional<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayAdminGuardrailMcpMappingRequestBuilder {
    pub fn run_on(
        mut self,
        value: Optional<Vec<GatewayAdminGuardrailMcpMappingRequestRunOnItem>>,
    ) -> Self {
        self.run_on = value;
        self
    }
    pub fn mcp_integration_capability_ids(mut self, value: Optional<Vec<String>>) -> Self {
        self.mcp_integration_capability_ids = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayAdminGuardrailMcpMappingRequest> {
        Ok(GatewayAdminGuardrailMcpMappingRequest {
            run_on: self.run_on,
            mcp_integration_capability_ids: self.mcp_integration_capability_ids,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayAdminGuardrailMcpMappingRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayAdminGuardrailMcpMappingRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayAdminGuardrailMcpMappingRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAdminGuardrailMcpMappingRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayAdminGuardrailMcpMappingRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAdminGuardrailMcpMappingRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000569`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayAdminGuardrailMcpMappingRequestRunOnItem {
    Input,
    Output,
    Unknown(String),
}
impl GatewayAdminGuardrailMcpMappingRequestRunOnItem {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Input => "input",
            Self::Output => "output",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayAdminGuardrailMcpMappingRequestRunOnItem {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayAdminGuardrailMcpMappingRequestRunOnItem {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "input" => Self::Input,
            "output" => Self::Output,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayAdminGuardrailMcpMappingRequestRunOnItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAdminGuardrailMcpMappingRequestRunOnItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000573`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayAdminGuardrailMcpSyncRequest {
    #[serde(rename = "mcp_servers")]
    pub mcp_servers: TypedMap<GatewayAdminGuardrailMcpMappingRequest>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayAdminGuardrailMcpSyncRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["mcp_servers"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("mcp_servers", &self.mcp_servers)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayAdminGuardrailMcpSyncRequest {
    pub fn builder() -> GatewayAdminGuardrailMcpSyncRequestBuilder {
        GatewayAdminGuardrailMcpSyncRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000573";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayAdminGuardrailMcpSyncRequestBuilder {
    mcp_servers: Option<TypedMap<GatewayAdminGuardrailMcpMappingRequest>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayAdminGuardrailMcpSyncRequestBuilder {
    pub fn mcp_servers(mut self, value: TypedMap<GatewayAdminGuardrailMcpMappingRequest>) -> Self {
        self.mcp_servers = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayAdminGuardrailMcpSyncRequest> {
        Ok(GatewayAdminGuardrailMcpSyncRequest {
            mcp_servers: self
                .mcp_servers
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayAdminGuardrailMcpSyncRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayAdminGuardrailMcpSyncRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayAdminGuardrailMcpSyncRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAdminGuardrailMcpSyncRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayAdminGuardrailMcpSyncRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAdminGuardrailMcpSyncRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000559`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayAdminGuardrailUpdateResponse {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "slug")]
    pub slug: String,
    #[serde(rename = "version_id", default)]
    pub version_id: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayAdminGuardrailUpdateResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "slug", "version_id"];
        if self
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
        if !self.version_id.is_unset() {
            map.serialize_entry("version_id", &self.version_id)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayAdminGuardrailUpdateResponse {
    pub fn builder() -> GatewayAdminGuardrailUpdateResponseBuilder {
        GatewayAdminGuardrailUpdateResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000559";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayAdminGuardrailUpdateResponseBuilder {
    id: Option<String>,
    slug: Option<String>,
    version_id: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayAdminGuardrailUpdateResponseBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn slug(mut self, value: String) -> Self {
        self.slug = Some(value);
        self
    }
    pub fn version_id(mut self, value: Optional<String>) -> Self {
        self.version_id = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayAdminGuardrailUpdateResponse> {
        Ok(GatewayAdminGuardrailUpdateResponse {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            slug: self
                .slug
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            version_id: self.version_id,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayAdminGuardrailUpdateResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayAdminGuardrailUpdateResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayAdminGuardrailUpdateResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAdminGuardrailUpdateResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayAdminGuardrailUpdateResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAdminGuardrailUpdateResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000322`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayAllowedRequestTypesParameters {
    #[serde(rename = "allowedTypes", default)]
    pub allowed_types: Optional<Vec<String>>,
    #[serde(rename = "blockedTypes", default)]
    pub blocked_types: Optional<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayAllowedRequestTypesParameters {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["allowedTypes", "blockedTypes"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.allowed_types.is_unset() {
            map.serialize_entry("allowedTypes", &self.allowed_types)?;
        }
        if !self.blocked_types.is_unset() {
            map.serialize_entry("blockedTypes", &self.blocked_types)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayAllowedRequestTypesParameters {
    pub fn builder() -> GatewayAllowedRequestTypesParametersBuilder {
        GatewayAllowedRequestTypesParametersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000322";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayAllowedRequestTypesParametersBuilder {
    allowed_types: Optional<Vec<String>>,
    blocked_types: Optional<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayAllowedRequestTypesParametersBuilder {
    pub fn allowed_types(mut self, value: Optional<Vec<String>>) -> Self {
        self.allowed_types = value;
        self
    }
    pub fn blocked_types(mut self, value: Optional<Vec<String>>) -> Self {
        self.blocked_types = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayAllowedRequestTypesParameters> {
        Ok(GatewayAllowedRequestTypesParameters {
            allowed_types: self.allowed_types,
            blocked_types: self.blocked_types,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayAllowedRequestTypesParameters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayAllowedRequestTypesParameters::parse(value, mode)
    }
}
impl fmt::Debug for GatewayAllowedRequestTypesParametersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAllowedRequestTypesParametersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayAllowedRequestTypesParameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAllowedRequestTypesParameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007253`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayApiKey {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name", default)]
    pub name: Optional<String>,
    #[serde(rename = "object", default)]
    pub object: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayApiKey {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "name", "object"];
        if self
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
        if !self.object.is_unset() {
            map.serialize_entry("object", &self.object)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayApiKey {
    pub fn builder() -> GatewayApiKeyBuilder {
        GatewayApiKeyBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007253";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayApiKeyBuilder {
    id: Option<String>,
    name: Optional<String>,
    object: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayApiKeyBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn name(mut self, value: Optional<String>) -> Self {
        self.name = value;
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
    pub fn build(self) -> crate::Result<GatewayApiKey> {
        Ok(GatewayApiKey {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self.name,
            object: self.object,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<GatewayApiKey> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayApiKey::parse(value, mode)
    }
}
impl fmt::Debug for GatewayApiKeyBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayApiKeyBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayApiKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayApiKey([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006322`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayApiKeyCreateRequest {
    Variant1(GatewayUserApiKeyCreateRequest),
    Variant2(GatewayServiceApiKeyCreateRequest),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayApiKeyCreateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayApiKeyCreateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006962`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayApiKeyCreateResponse {
    #[serde(rename = "id", default)]
    pub id: Optional<String>,
    #[serde(rename = "slug", default)]
    pub slug: Optional<String>,
    #[serde(rename = "version_id", default)]
    pub version_id: Optional<String>,
    #[serde(rename = "success", default)]
    pub success: Optional<bool>,
    #[serde(rename = "data", default)]
    pub data: Patch<GatewayApiKeyCreateResponseData>,
    #[serde(rename = "key", default)]
    pub key: Optional<String>,
    #[serde(rename = "object", default)]
    pub object: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayApiKeyCreateResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "slug",
            "version_id",
            "success",
            "data",
            "key",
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
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        if !self.slug.is_unset() {
            map.serialize_entry("slug", &self.slug)?;
        }
        if !self.version_id.is_unset() {
            map.serialize_entry("version_id", &self.version_id)?;
        }
        if !self.success.is_unset() {
            map.serialize_entry("success", &self.success)?;
        }
        if !self.data.is_unset() {
            map.serialize_entry("data", &self.data)?;
        }
        if !self.key.is_unset() {
            map.serialize_entry("key", &self.key)?;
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
impl GatewayApiKeyCreateResponse {
    pub fn builder() -> GatewayApiKeyCreateResponseBuilder {
        GatewayApiKeyCreateResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006962";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayApiKeyCreateResponseBuilder {
    id: Optional<String>,
    slug: Optional<String>,
    version_id: Optional<String>,
    success: Optional<bool>,
    data: Patch<GatewayApiKeyCreateResponseData>,
    key: Optional<String>,
    object: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayApiKeyCreateResponseBuilder {
    pub fn id(mut self, value: Optional<String>) -> Self {
        self.id = value;
        self
    }
    pub fn slug(mut self, value: Optional<String>) -> Self {
        self.slug = value;
        self
    }
    pub fn version_id(mut self, value: Optional<String>) -> Self {
        self.version_id = value;
        self
    }
    pub fn success(mut self, value: Optional<bool>) -> Self {
        self.success = value;
        self
    }
    pub fn data(mut self, value: Patch<GatewayApiKeyCreateResponseData>) -> Self {
        self.data = value;
        self
    }
    pub fn key(mut self, value: Optional<String>) -> Self {
        self.key = value;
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
    pub fn build(self) -> crate::Result<GatewayApiKeyCreateResponse> {
        Ok(GatewayApiKeyCreateResponse {
            id: self.id,
            slug: self.slug,
            version_id: self.version_id,
            success: self.success,
            data: self.data,
            key: self.key,
            object: self.object,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayApiKeyCreateResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayApiKeyCreateResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayApiKeyCreateResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayApiKeyCreateResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayApiKeyCreateResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayApiKeyCreateResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006947`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayApiKeyCreateResponseData {
    Variant1(GatewayApiKeyCreateResponseDataVariant1),
    Variant2(String),
    Variant3(GatewayApiKeyCreateResponseDataVariant3),
    Variant4(bool),
    Variant5(Vec<JsonValue>),
    Variant6(()),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayApiKeyCreateResponseData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayApiKeyCreateResponseData([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006948`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayApiKeyCreateResponseDataVariant1 {
    #[serde(rename = "id", default)]
    pub id: Optional<String>,
    #[serde(rename = "slug", default)]
    pub slug: Optional<String>,
    #[serde(rename = "version_id", default)]
    pub version_id: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayApiKeyCreateResponseDataVariant1 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "slug", "version_id"];
        if self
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
        if !self.version_id.is_unset() {
            map.serialize_entry("version_id", &self.version_id)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayApiKeyCreateResponseDataVariant1 {
    pub fn builder() -> GatewayApiKeyCreateResponseDataVariant1Builder {
        GatewayApiKeyCreateResponseDataVariant1Builder::default()
    }
    pub const SCHEMA: &'static str = "s006948";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayApiKeyCreateResponseDataVariant1Builder {
    id: Optional<String>,
    slug: Optional<String>,
    version_id: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayApiKeyCreateResponseDataVariant1Builder {
    pub fn id(mut self, value: Optional<String>) -> Self {
        self.id = value;
        self
    }
    pub fn slug(mut self, value: Optional<String>) -> Self {
        self.slug = value;
        self
    }
    pub fn version_id(mut self, value: Optional<String>) -> Self {
        self.version_id = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayApiKeyCreateResponseDataVariant1> {
        Ok(GatewayApiKeyCreateResponseDataVariant1 {
            id: self.id,
            slug: self.slug,
            version_id: self.version_id,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayApiKeyCreateResponseDataVariant1> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayApiKeyCreateResponseDataVariant1::parse(value, mode)
    }
}
impl fmt::Debug for GatewayApiKeyCreateResponseDataVariant1Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayApiKeyCreateResponseDataVariant1Builder([REDACTED])")
    }
}
impl fmt::Debug for GatewayApiKeyCreateResponseDataVariant1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayApiKeyCreateResponseDataVariant1([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006957`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize)]
#[serde(transparent)]
pub struct GatewayApiKeyCreateResponseDataVariant3(FiniteNumber);
impl GatewayApiKeyCreateResponseDataVariant3 {
    pub fn new(value: FiniteNumber) -> crate::Result<Self> {
        crate::validation::parse(
            "s006957",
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
impl<'de> Deserialize<'de> for GatewayApiKeyCreateResponseDataVariant3 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = FiniteNumber::deserialize(d)?;
        Self::new(value).map_err(|_| serde::de::Error::custom("number contract mismatch"))
    }
}
impl fmt::Debug for GatewayApiKeyCreateResponseDataVariant3 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayApiKeyCreateResponseDataVariant3([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006347`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayApiKeyRotateRequest {
    #[serde(rename = "key_transition_period_ms", default)]
    pub key_transition_period_ms: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayApiKeyRotateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["key_transition_period_ms"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.key_transition_period_ms.is_unset() {
            map.serialize_entry("key_transition_period_ms", &self.key_transition_period_ms)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayApiKeyRotateRequest {
    pub fn builder() -> GatewayApiKeyRotateRequestBuilder {
        GatewayApiKeyRotateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006347";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayApiKeyRotateRequestBuilder {
    key_transition_period_ms: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayApiKeyRotateRequestBuilder {
    pub fn key_transition_period_ms(mut self, value: Optional<FiniteNumber>) -> Self {
        self.key_transition_period_ms = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayApiKeyRotateRequest> {
        Ok(GatewayApiKeyRotateRequest {
            key_transition_period_ms: self.key_transition_period_ms,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayApiKeyRotateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayApiKeyRotateRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayApiKeyRotateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayApiKeyRotateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayApiKeyRotateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayApiKeyRotateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007269`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayApiKeyRotateResponse {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "key")]
    pub key: String,
    #[serde(rename = "key_transition_expires_at")]
    pub key_transition_expires_at: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayApiKeyRotateResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "key", "key_transition_expires_at"];
        if self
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
        map.serialize_entry("key", &self.key)?;
        map.serialize_entry("key_transition_expires_at", &self.key_transition_expires_at)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayApiKeyRotateResponse {
    pub fn builder() -> GatewayApiKeyRotateResponseBuilder {
        GatewayApiKeyRotateResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007269";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayApiKeyRotateResponseBuilder {
    id: Option<String>,
    key: Option<String>,
    key_transition_expires_at: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayApiKeyRotateResponseBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn key(mut self, value: String) -> Self {
        self.key = Some(value);
        self
    }
    pub fn key_transition_expires_at(mut self, value: String) -> Self {
        self.key_transition_expires_at = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayApiKeyRotateResponse> {
        Ok(GatewayApiKeyRotateResponse {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            key: self
                .key
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            key_transition_expires_at: self
                .key_transition_expires_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayApiKeyRotateResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayApiKeyRotateResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayApiKeyRotateResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayApiKeyRotateResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayApiKeyRotateResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayApiKeyRotateResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006289`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayApiKeyRotationPolicy {
    #[serde(rename = "rotation_period", default)]
    pub rotation_period: Patch<GatewayApiKeyRotationPolicyRotationPeriod>,
    #[serde(rename = "next_rotation_at", default)]
    pub next_rotation_at: Patch<String>,
    #[serde(rename = "key_transition_period_ms", default)]
    pub key_transition_period_ms: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayApiKeyRotationPolicy {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "rotation_period",
            "next_rotation_at",
            "key_transition_period_ms",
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
        if !self.rotation_period.is_unset() {
            map.serialize_entry("rotation_period", &self.rotation_period)?;
        }
        if !self.next_rotation_at.is_unset() {
            map.serialize_entry("next_rotation_at", &self.next_rotation_at)?;
        }
        if !self.key_transition_period_ms.is_unset() {
            map.serialize_entry("key_transition_period_ms", &self.key_transition_period_ms)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayApiKeyRotationPolicy {
    pub fn builder() -> GatewayApiKeyRotationPolicyBuilder {
        GatewayApiKeyRotationPolicyBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006289";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayApiKeyRotationPolicyBuilder {
    rotation_period: Patch<GatewayApiKeyRotationPolicyRotationPeriod>,
    next_rotation_at: Patch<String>,
    key_transition_period_ms: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayApiKeyRotationPolicyBuilder {
    pub fn rotation_period(
        mut self,
        value: Patch<GatewayApiKeyRotationPolicyRotationPeriod>,
    ) -> Self {
        self.rotation_period = value;
        self
    }
    pub fn next_rotation_at(mut self, value: Patch<String>) -> Self {
        self.next_rotation_at = value;
        self
    }
    pub fn key_transition_period_ms(mut self, value: Optional<FiniteNumber>) -> Self {
        self.key_transition_period_ms = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayApiKeyRotationPolicy> {
        Ok(GatewayApiKeyRotationPolicy {
            rotation_period: self.rotation_period,
            next_rotation_at: self.next_rotation_at,
            key_transition_period_ms: self.key_transition_period_ms,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayApiKeyRotationPolicy> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayApiKeyRotationPolicy::parse(value, mode)
    }
}
impl fmt::Debug for GatewayApiKeyRotationPolicyBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayApiKeyRotationPolicyBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayApiKeyRotationPolicy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayApiKeyRotationPolicy([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006295`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayApiKeyRotationPolicyRotationPeriod {
    Monthly,
    Weekly,
    Unknown(String),
}
impl GatewayApiKeyRotationPolicyRotationPeriod {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Monthly => "monthly",
            Self::Weekly => "weekly",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayApiKeyRotationPolicyRotationPeriod {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayApiKeyRotationPolicyRotationPeriod {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "monthly" => Self::Monthly,
            "weekly" => Self::Weekly,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayApiKeyRotationPolicyRotationPeriod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayApiKeyRotationPolicyRotationPeriod([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006305`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayApiKeyScope(String);
impl GatewayApiKeyScope {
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
impl fmt::Debug for GatewayApiKeyScope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayApiKeyScope([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006323`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayApiKeyUpdateRequest {
    #[serde(rename = "name", default)]
    pub name: Optional<String>,
    #[serde(rename = "description", default)]
    pub description: Optional<String>,
    #[serde(rename = "scopes", default)]
    pub scopes: Optional<Vec<GatewayApiKeyScope>>,
    #[serde(rename = "rate_limits", default)]
    pub rate_limits: Patch<Vec<GatewayRateLimitInput>>,
    #[serde(rename = "usage_limits", default)]
    pub usage_limits: Patch<GatewayUsageLimitInput>,
    #[serde(rename = "reset_usage", default)]
    pub reset_usage: Optional<bool>,
    #[serde(rename = "defaults", default)]
    pub defaults: Patch<GatewayDefaultsInput>,
    #[serde(rename = "alert_emails", default)]
    pub alert_emails: Optional<Vec<String>>,
    #[serde(rename = "expires_at", default)]
    pub expires_at: Patch<String>,
    #[serde(rename = "rotation_policy", default)]
    pub rotation_policy: Patch<GatewayApiKeyRotationPolicy>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayApiKeyUpdateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "name",
            "description",
            "scopes",
            "rate_limits",
            "usage_limits",
            "reset_usage",
            "defaults",
            "alert_emails",
            "expires_at",
            "rotation_policy",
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
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.scopes.is_unset() {
            map.serialize_entry("scopes", &self.scopes)?;
        }
        if !self.rate_limits.is_unset() {
            map.serialize_entry("rate_limits", &self.rate_limits)?;
        }
        if !self.usage_limits.is_unset() {
            map.serialize_entry("usage_limits", &self.usage_limits)?;
        }
        if !self.reset_usage.is_unset() {
            map.serialize_entry("reset_usage", &self.reset_usage)?;
        }
        if !self.defaults.is_unset() {
            map.serialize_entry("defaults", &self.defaults)?;
        }
        if !self.alert_emails.is_unset() {
            map.serialize_entry("alert_emails", &self.alert_emails)?;
        }
        if !self.expires_at.is_unset() {
            map.serialize_entry("expires_at", &self.expires_at)?;
        }
        if !self.rotation_policy.is_unset() {
            map.serialize_entry("rotation_policy", &self.rotation_policy)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayApiKeyUpdateRequest {
    pub fn builder() -> GatewayApiKeyUpdateRequestBuilder {
        GatewayApiKeyUpdateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006323";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayApiKeyUpdateRequestBuilder {
    name: Optional<String>,
    description: Optional<String>,
    scopes: Optional<Vec<GatewayApiKeyScope>>,
    rate_limits: Patch<Vec<GatewayRateLimitInput>>,
    usage_limits: Patch<GatewayUsageLimitInput>,
    reset_usage: Optional<bool>,
    defaults: Patch<GatewayDefaultsInput>,
    alert_emails: Optional<Vec<String>>,
    expires_at: Patch<String>,
    rotation_policy: Patch<GatewayApiKeyRotationPolicy>,
    extensions: Extensions<JsonValue>,
}
impl GatewayApiKeyUpdateRequestBuilder {
    pub fn name(mut self, value: Optional<String>) -> Self {
        self.name = value;
        self
    }
    pub fn description(mut self, value: Optional<String>) -> Self {
        self.description = value;
        self
    }
    pub fn scopes(mut self, value: Optional<Vec<GatewayApiKeyScope>>) -> Self {
        self.scopes = value;
        self
    }
    pub fn rate_limits(mut self, value: Patch<Vec<GatewayRateLimitInput>>) -> Self {
        self.rate_limits = value;
        self
    }
    pub fn usage_limits(mut self, value: Patch<GatewayUsageLimitInput>) -> Self {
        self.usage_limits = value;
        self
    }
    pub fn reset_usage(mut self, value: Optional<bool>) -> Self {
        self.reset_usage = value;
        self
    }
    pub fn defaults(mut self, value: Patch<GatewayDefaultsInput>) -> Self {
        self.defaults = value;
        self
    }
    pub fn alert_emails(mut self, value: Optional<Vec<String>>) -> Self {
        self.alert_emails = value;
        self
    }
    pub fn expires_at(mut self, value: Patch<String>) -> Self {
        self.expires_at = value;
        self
    }
    pub fn rotation_policy(mut self, value: Patch<GatewayApiKeyRotationPolicy>) -> Self {
        self.rotation_policy = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayApiKeyUpdateRequest> {
        Ok(GatewayApiKeyUpdateRequest {
            name: self.name,
            description: self.description,
            scopes: self.scopes,
            rate_limits: self.rate_limits,
            usage_limits: self.usage_limits,
            reset_usage: self.reset_usage,
            defaults: self.defaults,
            alert_emails: self.alert_emails,
            expires_at: self.expires_at,
            rotation_policy: self.rotation_policy,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayApiKeyUpdateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayApiKeyUpdateRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayApiKeyUpdateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayApiKeyUpdateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayApiKeyUpdateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayApiKeyUpdateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000340`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayAporiaParameters {
    #[serde(rename = "projectID")]
    pub project_id: String,
    #[serde(rename = "timeout", default)]
    pub timeout: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayAporiaParameters {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["projectID", "timeout"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("projectID", &self.project_id)?;
        if !self.timeout.is_unset() {
            map.serialize_entry("timeout", &self.timeout)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayAporiaParameters {
    pub fn builder() -> GatewayAporiaParametersBuilder {
        GatewayAporiaParametersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000340";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayAporiaParametersBuilder {
    project_id: Option<String>,
    timeout: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayAporiaParametersBuilder {
    pub fn project_id(mut self, value: String) -> Self {
        self.project_id = Some(value);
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
    pub fn build(self) -> crate::Result<GatewayAporiaParameters> {
        Ok(GatewayAporiaParameters {
            project_id: self
                .project_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            timeout: self.timeout,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayAporiaParameters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayAporiaParameters::parse(value, mode)
    }
}
impl fmt::Debug for GatewayAporiaParametersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAporiaParametersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayAporiaParameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAporiaParameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007713`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayAuditLogRecord {
    #[serde(rename = "timestamp")]
    pub timestamp: String,
    #[serde(rename = "method")]
    pub method: String,
    #[serde(rename = "uri")]
    pub uri: String,
    #[serde(rename = "request_id")]
    pub request_id: String,
    #[serde(rename = "request_body")]
    pub request_body: String,
    #[serde(rename = "query_params")]
    pub query_params: String,
    #[serde(rename = "request_headers")]
    pub request_headers: String,
    #[serde(rename = "user_id")]
    pub user_id: String,
    #[serde(rename = "user_type")]
    pub user_type: String,
    #[serde(rename = "organisation_id")]
    pub organisation_id: String,
    #[serde(rename = "workspace_id")]
    pub workspace_id: String,
    #[serde(rename = "response_status_code")]
    pub response_status_code: FiniteNumber,
    #[serde(rename = "resource_type")]
    pub resource_type: String,
    #[serde(rename = "action")]
    pub action: String,
    #[serde(rename = "client_ip")]
    pub client_ip: String,
    #[serde(rename = "country")]
    pub country: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayAuditLogRecord {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "timestamp",
            "method",
            "uri",
            "request_id",
            "request_body",
            "query_params",
            "request_headers",
            "user_id",
            "user_type",
            "organisation_id",
            "workspace_id",
            "response_status_code",
            "resource_type",
            "action",
            "client_ip",
            "country",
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
        map.serialize_entry("timestamp", &self.timestamp)?;
        map.serialize_entry("method", &self.method)?;
        map.serialize_entry("uri", &self.uri)?;
        map.serialize_entry("request_id", &self.request_id)?;
        map.serialize_entry("request_body", &self.request_body)?;
        map.serialize_entry("query_params", &self.query_params)?;
        map.serialize_entry("request_headers", &self.request_headers)?;
        map.serialize_entry("user_id", &self.user_id)?;
        map.serialize_entry("user_type", &self.user_type)?;
        map.serialize_entry("organisation_id", &self.organisation_id)?;
        map.serialize_entry("workspace_id", &self.workspace_id)?;
        map.serialize_entry("response_status_code", &self.response_status_code)?;
        map.serialize_entry("resource_type", &self.resource_type)?;
        map.serialize_entry("action", &self.action)?;
        map.serialize_entry("client_ip", &self.client_ip)?;
        map.serialize_entry("country", &self.country)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayAuditLogRecord {
    pub fn builder() -> GatewayAuditLogRecordBuilder {
        GatewayAuditLogRecordBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007713";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayAuditLogRecordBuilder {
    timestamp: Option<String>,
    method: Option<String>,
    uri: Option<String>,
    request_id: Option<String>,
    request_body: Option<String>,
    query_params: Option<String>,
    request_headers: Option<String>,
    user_id: Option<String>,
    user_type: Option<String>,
    organisation_id: Option<String>,
    workspace_id: Option<String>,
    response_status_code: Option<FiniteNumber>,
    resource_type: Option<String>,
    action: Option<String>,
    client_ip: Option<String>,
    country: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayAuditLogRecordBuilder {
    pub fn timestamp(mut self, value: String) -> Self {
        self.timestamp = Some(value);
        self
    }
    pub fn method(mut self, value: String) -> Self {
        self.method = Some(value);
        self
    }
    pub fn uri(mut self, value: String) -> Self {
        self.uri = Some(value);
        self
    }
    pub fn request_id(mut self, value: String) -> Self {
        self.request_id = Some(value);
        self
    }
    pub fn request_body(mut self, value: String) -> Self {
        self.request_body = Some(value);
        self
    }
    pub fn query_params(mut self, value: String) -> Self {
        self.query_params = Some(value);
        self
    }
    pub fn request_headers(mut self, value: String) -> Self {
        self.request_headers = Some(value);
        self
    }
    pub fn user_id(mut self, value: String) -> Self {
        self.user_id = Some(value);
        self
    }
    pub fn user_type(mut self, value: String) -> Self {
        self.user_type = Some(value);
        self
    }
    pub fn organisation_id(mut self, value: String) -> Self {
        self.organisation_id = Some(value);
        self
    }
    pub fn workspace_id(mut self, value: String) -> Self {
        self.workspace_id = Some(value);
        self
    }
    pub fn response_status_code(mut self, value: FiniteNumber) -> Self {
        self.response_status_code = Some(value);
        self
    }
    pub fn resource_type(mut self, value: String) -> Self {
        self.resource_type = Some(value);
        self
    }
    pub fn action(mut self, value: String) -> Self {
        self.action = Some(value);
        self
    }
    pub fn client_ip(mut self, value: String) -> Self {
        self.client_ip = Some(value);
        self
    }
    pub fn country(mut self, value: String) -> Self {
        self.country = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayAuditLogRecord> {
        Ok(GatewayAuditLogRecord {
            timestamp: self
                .timestamp
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            method: self
                .method
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            uri: self
                .uri
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            request_id: self
                .request_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            request_body: self
                .request_body
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            query_params: self
                .query_params
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            request_headers: self
                .request_headers
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            user_id: self
                .user_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            user_type: self
                .user_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            organisation_id: self
                .organisation_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            workspace_id: self
                .workspace_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            response_status_code: self
                .response_status_code
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            resource_type: self
                .resource_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            action: self
                .action
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            client_ip: self
                .client_ip
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            country: self
                .country
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayAuditLogRecord> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayAuditLogRecord::parse(value, mode)
    }
}
impl fmt::Debug for GatewayAuditLogRecordBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAuditLogRecordBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayAuditLogRecord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAuditLogRecord([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007731`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayAuditLogsResponse {
    #[serde(rename = "records")]
    pub records: Vec<GatewayAuditLogRecord>,
    #[serde(rename = "total", default)]
    pub total: Optional<FiniteNumber>,
    #[serde(rename = "object", default)]
    pub object: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayAuditLogsResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["records", "total", "object"];
        if self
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
        if !self.total.is_unset() {
            map.serialize_entry("total", &self.total)?;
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
impl GatewayAuditLogsResponse {
    pub fn builder() -> GatewayAuditLogsResponseBuilder {
        GatewayAuditLogsResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007731";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayAuditLogsResponseBuilder {
    records: Option<Vec<GatewayAuditLogRecord>>,
    total: Optional<FiniteNumber>,
    object: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayAuditLogsResponseBuilder {
    pub fn records(mut self, value: Vec<GatewayAuditLogRecord>) -> Self {
        self.records = Some(value);
        self
    }
    pub fn total(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total = value;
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
    pub fn build(self) -> crate::Result<GatewayAuditLogsResponse> {
        Ok(GatewayAuditLogsResponse {
            records: self
                .records
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total: self.total,
            object: self.object,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayAuditLogsResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayAuditLogsResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayAuditLogsResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAuditLogsResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayAuditLogsResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAuditLogsResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006604`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayAzureAIConfiguration {
    #[serde(rename = "azure_auth_mode")]
    pub azure_auth_mode: GatewayAzureAIConfigurationAzureAuthMode,
    #[serde(rename = "azure_foundry_url")]
    pub azure_foundry_url: String,
    #[serde(rename = "azure_api_version", default)]
    pub azure_api_version: Optional<String>,
    #[serde(rename = "azure_deployment_name", default)]
    pub azure_deployment_name: Optional<String>,
    #[serde(rename = "azure_entra_tenant_id", default)]
    pub azure_entra_tenant_id: Optional<String>,
    #[serde(rename = "azure_entra_client_id", default)]
    pub azure_entra_client_id: Optional<String>,
    #[serde(rename = "azure_entra_client_secret", default)]
    pub azure_entra_client_secret: Optional<String>,
    #[serde(rename = "azure_managed_client_id", default)]
    pub azure_managed_client_id: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayAzureAIConfiguration {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "azure_auth_mode",
            "azure_foundry_url",
            "azure_api_version",
            "azure_deployment_name",
            "azure_entra_tenant_id",
            "azure_entra_client_id",
            "azure_entra_client_secret",
            "azure_managed_client_id",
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
        map.serialize_entry("azure_foundry_url", &self.azure_foundry_url)?;
        if !self.azure_api_version.is_unset() {
            map.serialize_entry("azure_api_version", &self.azure_api_version)?;
        }
        if !self.azure_deployment_name.is_unset() {
            map.serialize_entry("azure_deployment_name", &self.azure_deployment_name)?;
        }
        if !self.azure_entra_tenant_id.is_unset() {
            map.serialize_entry("azure_entra_tenant_id", &self.azure_entra_tenant_id)?;
        }
        if !self.azure_entra_client_id.is_unset() {
            map.serialize_entry("azure_entra_client_id", &self.azure_entra_client_id)?;
        }
        if !self.azure_entra_client_secret.is_unset() {
            map.serialize_entry("azure_entra_client_secret", &self.azure_entra_client_secret)?;
        }
        if !self.azure_managed_client_id.is_unset() {
            map.serialize_entry("azure_managed_client_id", &self.azure_managed_client_id)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayAzureAIConfiguration {
    pub fn builder() -> GatewayAzureAIConfigurationBuilder {
        GatewayAzureAIConfigurationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006604";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayAzureAIConfigurationBuilder {
    azure_auth_mode: Option<GatewayAzureAIConfigurationAzureAuthMode>,
    azure_foundry_url: Option<String>,
    azure_api_version: Optional<String>,
    azure_deployment_name: Optional<String>,
    azure_entra_tenant_id: Optional<String>,
    azure_entra_client_id: Optional<String>,
    azure_entra_client_secret: Optional<String>,
    azure_managed_client_id: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayAzureAIConfigurationBuilder {
    pub fn azure_auth_mode(mut self, value: GatewayAzureAIConfigurationAzureAuthMode) -> Self {
        self.azure_auth_mode = Some(value);
        self
    }
    pub fn azure_foundry_url(mut self, value: String) -> Self {
        self.azure_foundry_url = Some(value);
        self
    }
    pub fn azure_api_version(mut self, value: Optional<String>) -> Self {
        self.azure_api_version = value;
        self
    }
    pub fn azure_deployment_name(mut self, value: Optional<String>) -> Self {
        self.azure_deployment_name = value;
        self
    }
    pub fn azure_entra_tenant_id(mut self, value: Optional<String>) -> Self {
        self.azure_entra_tenant_id = value;
        self
    }
    pub fn azure_entra_client_id(mut self, value: Optional<String>) -> Self {
        self.azure_entra_client_id = value;
        self
    }
    pub fn azure_entra_client_secret(mut self, value: Optional<String>) -> Self {
        self.azure_entra_client_secret = value;
        self
    }
    pub fn azure_managed_client_id(mut self, value: Optional<String>) -> Self {
        self.azure_managed_client_id = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayAzureAIConfiguration> {
        Ok(GatewayAzureAIConfiguration {
            azure_auth_mode: self
                .azure_auth_mode
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            azure_foundry_url: self
                .azure_foundry_url
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            azure_api_version: self.azure_api_version,
            azure_deployment_name: self.azure_deployment_name,
            azure_entra_tenant_id: self.azure_entra_tenant_id,
            azure_entra_client_id: self.azure_entra_client_id,
            azure_entra_client_secret: self.azure_entra_client_secret,
            azure_managed_client_id: self.azure_managed_client_id,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayAzureAIConfiguration> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayAzureAIConfiguration::parse(value, mode)
    }
}
impl fmt::Debug for GatewayAzureAIConfigurationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAzureAIConfigurationBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayAzureAIConfiguration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAzureAIConfiguration([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006555`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayAzureAIConfigurationAzureAuthMode {
    Default,
    Entra,
    Managed,
    Unknown(String),
}
impl GatewayAzureAIConfigurationAzureAuthMode {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Default => "default",
            Self::Entra => "entra",
            Self::Managed => "managed",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayAzureAIConfigurationAzureAuthMode {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayAzureAIConfigurationAzureAuthMode {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "default" => Self::Default,
            "entra" => Self::Entra,
            "managed" => Self::Managed,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayAzureAIConfigurationAzureAuthMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAzureAIConfigurationAzureAuthMode([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000450`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayAzureContentSafetyParameters {
    #[serde(rename = "blocklistNames", default)]
    pub blocklist_names: Optional<Vec<String>>,
    #[serde(rename = "apiVersion", default)]
    pub api_version: Optional<String>,
    #[serde(rename = "severity", default)]
    pub severity: Optional<FiniteNumber>,
    #[serde(rename = "categories", default)]
    pub categories: Optional<Vec<String>>,
    #[serde(rename = "timeout", default)]
    pub timeout: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayAzureContentSafetyParameters {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "blocklistNames",
            "apiVersion",
            "severity",
            "categories",
            "timeout",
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
        if !self.blocklist_names.is_unset() {
            map.serialize_entry("blocklistNames", &self.blocklist_names)?;
        }
        if !self.api_version.is_unset() {
            map.serialize_entry("apiVersion", &self.api_version)?;
        }
        if !self.severity.is_unset() {
            map.serialize_entry("severity", &self.severity)?;
        }
        if !self.categories.is_unset() {
            map.serialize_entry("categories", &self.categories)?;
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
impl GatewayAzureContentSafetyParameters {
    pub fn builder() -> GatewayAzureContentSafetyParametersBuilder {
        GatewayAzureContentSafetyParametersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000450";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayAzureContentSafetyParametersBuilder {
    blocklist_names: Optional<Vec<String>>,
    api_version: Optional<String>,
    severity: Optional<FiniteNumber>,
    categories: Optional<Vec<String>>,
    timeout: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayAzureContentSafetyParametersBuilder {
    pub fn blocklist_names(mut self, value: Optional<Vec<String>>) -> Self {
        self.blocklist_names = value;
        self
    }
    pub fn api_version(mut self, value: Optional<String>) -> Self {
        self.api_version = value;
        self
    }
    pub fn severity(mut self, value: Optional<FiniteNumber>) -> Self {
        self.severity = value;
        self
    }
    pub fn categories(mut self, value: Optional<Vec<String>>) -> Self {
        self.categories = value;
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
    pub fn build(self) -> crate::Result<GatewayAzureContentSafetyParameters> {
        Ok(GatewayAzureContentSafetyParameters {
            blocklist_names: self.blocklist_names,
            api_version: self.api_version,
            severity: self.severity,
            categories: self.categories,
            timeout: self.timeout,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayAzureContentSafetyParameters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayAzureContentSafetyParameters::parse(value, mode)
    }
}
impl fmt::Debug for GatewayAzureContentSafetyParametersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAzureContentSafetyParametersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayAzureContentSafetyParameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAzureContentSafetyParameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001784`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayAzureDeploymentConfig {
    #[serde(rename = "alias", default)]
    pub alias: Optional<String>,
    #[serde(rename = "azure_api_version")]
    pub azure_api_version: String,
    #[serde(rename = "azure_deployment_name")]
    pub azure_deployment_name: String,
    #[serde(rename = "is_default", default)]
    pub is_default: Optional<bool>,
    #[serde(rename = "azure_model_slug")]
    pub azure_model_slug: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayAzureDeploymentConfig {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "alias",
            "azure_api_version",
            "azure_deployment_name",
            "is_default",
            "azure_model_slug",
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
        if !self.alias.is_unset() {
            map.serialize_entry("alias", &self.alias)?;
        }
        map.serialize_entry("azure_api_version", &self.azure_api_version)?;
        map.serialize_entry("azure_deployment_name", &self.azure_deployment_name)?;
        if !self.is_default.is_unset() {
            map.serialize_entry("is_default", &self.is_default)?;
        }
        map.serialize_entry("azure_model_slug", &self.azure_model_slug)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayAzureDeploymentConfig {
    pub fn builder() -> GatewayAzureDeploymentConfigBuilder {
        GatewayAzureDeploymentConfigBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001784";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayAzureDeploymentConfigBuilder {
    alias: Optional<String>,
    azure_api_version: Option<String>,
    azure_deployment_name: Option<String>,
    is_default: Optional<bool>,
    azure_model_slug: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayAzureDeploymentConfigBuilder {
    pub fn alias(mut self, value: Optional<String>) -> Self {
        self.alias = value;
        self
    }
    pub fn azure_api_version(mut self, value: String) -> Self {
        self.azure_api_version = Some(value);
        self
    }
    pub fn azure_deployment_name(mut self, value: String) -> Self {
        self.azure_deployment_name = Some(value);
        self
    }
    pub fn is_default(mut self, value: Optional<bool>) -> Self {
        self.is_default = value;
        self
    }
    pub fn azure_model_slug(mut self, value: String) -> Self {
        self.azure_model_slug = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayAzureDeploymentConfig> {
        Ok(GatewayAzureDeploymentConfig {
            alias: self.alias,
            azure_api_version: self
                .azure_api_version
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            azure_deployment_name: self
                .azure_deployment_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            is_default: self.is_default,
            azure_model_slug: self
                .azure_model_slug
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayAzureDeploymentConfig> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayAzureDeploymentConfig::parse(value, mode)
    }
}
impl fmt::Debug for GatewayAzureDeploymentConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAzureDeploymentConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayAzureDeploymentConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAzureDeploymentConfig([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006547`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayAzureDeploymentConfiguration {
    #[serde(rename = "alias", default)]
    pub alias: Optional<String>,
    #[serde(rename = "azure_api_version")]
    pub azure_api_version: String,
    #[serde(rename = "azure_deployment_name")]
    pub azure_deployment_name: String,
    #[serde(rename = "is_default", default)]
    pub is_default: Optional<bool>,
    #[serde(rename = "azure_model_slug")]
    pub azure_model_slug: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayAzureDeploymentConfiguration {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "alias",
            "azure_api_version",
            "azure_deployment_name",
            "is_default",
            "azure_model_slug",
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
        if !self.alias.is_unset() {
            map.serialize_entry("alias", &self.alias)?;
        }
        map.serialize_entry("azure_api_version", &self.azure_api_version)?;
        map.serialize_entry("azure_deployment_name", &self.azure_deployment_name)?;
        if !self.is_default.is_unset() {
            map.serialize_entry("is_default", &self.is_default)?;
        }
        map.serialize_entry("azure_model_slug", &self.azure_model_slug)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayAzureDeploymentConfiguration {
    pub fn builder() -> GatewayAzureDeploymentConfigurationBuilder {
        GatewayAzureDeploymentConfigurationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006547";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayAzureDeploymentConfigurationBuilder {
    alias: Optional<String>,
    azure_api_version: Option<String>,
    azure_deployment_name: Option<String>,
    is_default: Optional<bool>,
    azure_model_slug: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayAzureDeploymentConfigurationBuilder {
    pub fn alias(mut self, value: Optional<String>) -> Self {
        self.alias = value;
        self
    }
    pub fn azure_api_version(mut self, value: String) -> Self {
        self.azure_api_version = Some(value);
        self
    }
    pub fn azure_deployment_name(mut self, value: String) -> Self {
        self.azure_deployment_name = Some(value);
        self
    }
    pub fn is_default(mut self, value: Optional<bool>) -> Self {
        self.is_default = value;
        self
    }
    pub fn azure_model_slug(mut self, value: String) -> Self {
        self.azure_model_slug = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayAzureDeploymentConfiguration> {
        Ok(GatewayAzureDeploymentConfiguration {
            alias: self.alias,
            azure_api_version: self
                .azure_api_version
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            azure_deployment_name: self
                .azure_deployment_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            is_default: self.is_default,
            azure_model_slug: self
                .azure_model_slug
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayAzureDeploymentConfiguration> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayAzureDeploymentConfiguration::parse(value, mode)
    }
}
impl fmt::Debug for GatewayAzureDeploymentConfigurationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAzureDeploymentConfigurationBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayAzureDeploymentConfiguration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAzureDeploymentConfiguration([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006556`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayAzureOpenAIConfiguration {
    #[serde(rename = "azure_auth_mode")]
    pub azure_auth_mode: GatewayAzureAIConfigurationAzureAuthMode,
    #[serde(rename = "azure_resource_name")]
    pub azure_resource_name: String,
    #[serde(rename = "azure_deployment_config")]
    pub azure_deployment_config: Vec<GatewayAzureDeploymentConfiguration>,
    #[serde(rename = "azure_entra_tenant_id", default)]
    pub azure_entra_tenant_id: Optional<String>,
    #[serde(rename = "azure_entra_client_id", default)]
    pub azure_entra_client_id: Optional<String>,
    #[serde(rename = "azure_entra_client_secret", default)]
    pub azure_entra_client_secret: Optional<String>,
    #[serde(rename = "azure_managed_client_id", default)]
    pub azure_managed_client_id: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayAzureOpenAIConfiguration {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "azure_auth_mode",
            "azure_resource_name",
            "azure_deployment_config",
            "azure_entra_tenant_id",
            "azure_entra_client_id",
            "azure_entra_client_secret",
            "azure_managed_client_id",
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
        map.serialize_entry("azure_resource_name", &self.azure_resource_name)?;
        map.serialize_entry("azure_deployment_config", &self.azure_deployment_config)?;
        if !self.azure_entra_tenant_id.is_unset() {
            map.serialize_entry("azure_entra_tenant_id", &self.azure_entra_tenant_id)?;
        }
        if !self.azure_entra_client_id.is_unset() {
            map.serialize_entry("azure_entra_client_id", &self.azure_entra_client_id)?;
        }
        if !self.azure_entra_client_secret.is_unset() {
            map.serialize_entry("azure_entra_client_secret", &self.azure_entra_client_secret)?;
        }
        if !self.azure_managed_client_id.is_unset() {
            map.serialize_entry("azure_managed_client_id", &self.azure_managed_client_id)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayAzureOpenAIConfiguration {
    pub fn builder() -> GatewayAzureOpenAIConfigurationBuilder {
        GatewayAzureOpenAIConfigurationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006556";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayAzureOpenAIConfigurationBuilder {
    azure_auth_mode: Option<GatewayAzureAIConfigurationAzureAuthMode>,
    azure_resource_name: Option<String>,
    azure_deployment_config: Option<Vec<GatewayAzureDeploymentConfiguration>>,
    azure_entra_tenant_id: Optional<String>,
    azure_entra_client_id: Optional<String>,
    azure_entra_client_secret: Optional<String>,
    azure_managed_client_id: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayAzureOpenAIConfigurationBuilder {
    pub fn azure_auth_mode(mut self, value: GatewayAzureAIConfigurationAzureAuthMode) -> Self {
        self.azure_auth_mode = Some(value);
        self
    }
    pub fn azure_resource_name(mut self, value: String) -> Self {
        self.azure_resource_name = Some(value);
        self
    }
    pub fn azure_deployment_config(
        mut self,
        value: Vec<GatewayAzureDeploymentConfiguration>,
    ) -> Self {
        self.azure_deployment_config = Some(value);
        self
    }
    pub fn azure_entra_tenant_id(mut self, value: Optional<String>) -> Self {
        self.azure_entra_tenant_id = value;
        self
    }
    pub fn azure_entra_client_id(mut self, value: Optional<String>) -> Self {
        self.azure_entra_client_id = value;
        self
    }
    pub fn azure_entra_client_secret(mut self, value: Optional<String>) -> Self {
        self.azure_entra_client_secret = value;
        self
    }
    pub fn azure_managed_client_id(mut self, value: Optional<String>) -> Self {
        self.azure_managed_client_id = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayAzureOpenAIConfiguration> {
        Ok(GatewayAzureOpenAIConfiguration {
            azure_auth_mode: self
                .azure_auth_mode
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            azure_resource_name: self
                .azure_resource_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            azure_deployment_config: self
                .azure_deployment_config
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            azure_entra_tenant_id: self.azure_entra_tenant_id,
            azure_entra_client_id: self.azure_entra_client_id,
            azure_entra_client_secret: self.azure_entra_client_secret,
            azure_managed_client_id: self.azure_managed_client_id,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayAzureOpenAIConfiguration> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayAzureOpenAIConfiguration::parse(value, mode)
    }
}
impl fmt::Debug for GatewayAzureOpenAIConfigurationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAzureOpenAIConfigurationBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayAzureOpenAIConfiguration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAzureOpenAIConfiguration([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000464`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayAzurePIIParameters {
    #[serde(rename = "domain", default)]
    pub domain: Optional<String>,
    #[serde(rename = "apiVersion", default)]
    pub api_version: Optional<String>,
    #[serde(rename = "modelVersion", default)]
    pub model_version: Optional<String>,
    #[serde(rename = "redact", default)]
    pub redact: Optional<bool>,
    #[serde(rename = "timeout", default)]
    pub timeout: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayAzurePIIParameters {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["domain", "apiVersion", "modelVersion", "redact", "timeout"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.domain.is_unset() {
            map.serialize_entry("domain", &self.domain)?;
        }
        if !self.api_version.is_unset() {
            map.serialize_entry("apiVersion", &self.api_version)?;
        }
        if !self.model_version.is_unset() {
            map.serialize_entry("modelVersion", &self.model_version)?;
        }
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
impl GatewayAzurePIIParameters {
    pub fn builder() -> GatewayAzurePIIParametersBuilder {
        GatewayAzurePIIParametersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000464";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayAzurePIIParametersBuilder {
    domain: Optional<String>,
    api_version: Optional<String>,
    model_version: Optional<String>,
    redact: Optional<bool>,
    timeout: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayAzurePIIParametersBuilder {
    pub fn domain(mut self, value: Optional<String>) -> Self {
        self.domain = value;
        self
    }
    pub fn api_version(mut self, value: Optional<String>) -> Self {
        self.api_version = value;
        self
    }
    pub fn model_version(mut self, value: Optional<String>) -> Self {
        self.model_version = value;
        self
    }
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
    pub fn build(self) -> crate::Result<GatewayAzurePIIParameters> {
        Ok(GatewayAzurePIIParameters {
            domain: self.domain,
            api_version: self.api_version,
            model_version: self.model_version,
            redact: self.redact,
            timeout: self.timeout,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayAzurePIIParameters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayAzurePIIParameters::parse(value, mode)
    }
}
impl fmt::Debug for GatewayAzurePIIParametersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAzurePIIParametersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayAzurePIIParameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAzurePIIParameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000483`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayBasicParameters {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayBasicParameters {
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
impl GatewayBasicParameters {
    pub fn builder() -> GatewayBasicParametersBuilder {
        GatewayBasicParametersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000483";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayBasicParametersBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayBasicParametersBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayBasicParameters> {
        Ok(GatewayBasicParameters {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayBasicParameters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayBasicParameters::parse(value, mode)
    }
}
impl fmt::Debug for GatewayBasicParametersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayBasicParametersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayBasicParameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayBasicParameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006567`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayBedrockConfiguration {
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
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayBedrockConfiguration {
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayBedrockConfiguration {
    pub fn builder() -> GatewayBedrockConfigurationBuilder {
        GatewayBedrockConfigurationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006567";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayBedrockConfigurationBuilder {
    aws_auth_type: Option<GatewayBedrockConfigurationAwsAuthType>,
    aws_region: Option<String>,
    aws_access_key_id: Optional<String>,
    aws_secret_access_key: Optional<String>,
    aws_role_arn: Optional<String>,
    aws_external_id: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayBedrockConfigurationBuilder {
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
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayBedrockConfiguration> {
        Ok(GatewayBedrockConfiguration {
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
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayBedrockConfiguration> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayBedrockConfiguration::parse(value, mode)
    }
}
impl fmt::Debug for GatewayBedrockConfigurationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayBedrockConfigurationBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayBedrockConfiguration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayBedrockConfiguration([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006568`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayBedrockConfigurationAwsAuthType {
    AccessKey,
    AssumedRole,
    Unknown(String),
}
impl GatewayBedrockConfigurationAwsAuthType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::AccessKey => "accessKey",
            Self::AssumedRole => "assumedRole",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayBedrockConfigurationAwsAuthType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayBedrockConfigurationAwsAuthType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "accessKey" => Self::AccessKey,
            "assumedRole" => Self::AssumedRole,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayBedrockConfigurationAwsAuthType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayBedrockConfigurationAwsAuthType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000390`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayBedrockGuardParameters {
    #[serde(rename = "guardrailVersion")]
    pub guardrail_version: String,
    #[serde(rename = "guardrailId")]
    pub guardrail_id: String,
    #[serde(rename = "redact", default)]
    pub redact: Optional<bool>,
    #[serde(rename = "timeout", default)]
    pub timeout: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayBedrockGuardParameters {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["guardrailVersion", "guardrailId", "redact", "timeout"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("guardrailVersion", &self.guardrail_version)?;
        map.serialize_entry("guardrailId", &self.guardrail_id)?;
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
impl GatewayBedrockGuardParameters {
    pub fn builder() -> GatewayBedrockGuardParametersBuilder {
        GatewayBedrockGuardParametersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000390";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayBedrockGuardParametersBuilder {
    guardrail_version: Option<String>,
    guardrail_id: Option<String>,
    redact: Optional<bool>,
    timeout: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayBedrockGuardParametersBuilder {
    pub fn guardrail_version(mut self, value: String) -> Self {
        self.guardrail_version = Some(value);
        self
    }
    pub fn guardrail_id(mut self, value: String) -> Self {
        self.guardrail_id = Some(value);
        self
    }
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
    pub fn build(self) -> crate::Result<GatewayBedrockGuardParameters> {
        Ok(GatewayBedrockGuardParameters {
            guardrail_version: self
                .guardrail_version
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            guardrail_id: self
                .guardrail_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            redact: self.redact,
            timeout: self.timeout,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayBedrockGuardParameters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayBedrockGuardParameters::parse(value, mode)
    }
}
impl fmt::Debug for GatewayBedrockGuardParametersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayBedrockGuardParametersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayBedrockGuardParameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayBedrockGuardParameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001720`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayBulkSyncMcpServerMappingsRequest {
    #[serde(rename = "mcp_servers")]
    pub mcp_servers: GatewayBulkSyncMcpServerMappingsRequestMcpServers,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayBulkSyncMcpServerMappingsRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["mcp_servers"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("mcp_servers", &self.mcp_servers)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayBulkSyncMcpServerMappingsRequest {
    pub fn builder() -> GatewayBulkSyncMcpServerMappingsRequestBuilder {
        GatewayBulkSyncMcpServerMappingsRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001720";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayBulkSyncMcpServerMappingsRequestBuilder {
    mcp_servers: Option<GatewayBulkSyncMcpServerMappingsRequestMcpServers>,
    extensions: Extensions<JsonValue>,
}
impl GatewayBulkSyncMcpServerMappingsRequestBuilder {
    pub fn mcp_servers(mut self, value: GatewayBulkSyncMcpServerMappingsRequestMcpServers) -> Self {
        self.mcp_servers = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayBulkSyncMcpServerMappingsRequest> {
        Ok(GatewayBulkSyncMcpServerMappingsRequest {
            mcp_servers: self
                .mcp_servers
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayBulkSyncMcpServerMappingsRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayBulkSyncMcpServerMappingsRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayBulkSyncMcpServerMappingsRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayBulkSyncMcpServerMappingsRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayBulkSyncMcpServerMappingsRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayBulkSyncMcpServerMappingsRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001722`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayBulkSyncMcpServerMappingsRequestMcpServers {
    #[serde(flatten)]
    pub extensions:
        Extensions<OpenValue<GatewayBulkSyncMcpServerMappingsRequestMcpServersAdditionalValue>>,
}
impl Serialize for GatewayBulkSyncMcpServerMappingsRequestMcpServers {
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
impl GatewayBulkSyncMcpServerMappingsRequestMcpServers {
    pub fn builder() -> GatewayBulkSyncMcpServerMappingsRequestMcpServersBuilder {
        GatewayBulkSyncMcpServerMappingsRequestMcpServersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001722";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayBulkSyncMcpServerMappingsRequestMcpServersBuilder {
    extensions:
        Extensions<OpenValue<GatewayBulkSyncMcpServerMappingsRequestMcpServersAdditionalValue>>,
}
impl GatewayBulkSyncMcpServerMappingsRequestMcpServersBuilder {
    pub fn extension(
        mut self,
        key: impl Into<String>,
        value: OpenValue<GatewayBulkSyncMcpServerMappingsRequestMcpServersAdditionalValue>,
    ) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayBulkSyncMcpServerMappingsRequestMcpServers> {
        Ok(GatewayBulkSyncMcpServerMappingsRequestMcpServers {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayBulkSyncMcpServerMappingsRequestMcpServers> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayBulkSyncMcpServerMappingsRequestMcpServers::parse(value, mode)
    }
}
impl fmt::Debug for GatewayBulkSyncMcpServerMappingsRequestMcpServersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayBulkSyncMcpServerMappingsRequestMcpServersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayBulkSyncMcpServerMappingsRequestMcpServers {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayBulkSyncMcpServerMappingsRequestMcpServers([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001723`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayBulkSyncMcpServerMappingsRequestMcpServersAdditionalValue {
    #[serde(rename = "run_on", default)]
    pub run_on: Optional<Vec<String>>,
    #[serde(rename = "mcp_integration_capability_ids", default)]
    pub mcp_integration_capability_ids: Optional<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayBulkSyncMcpServerMappingsRequestMcpServersAdditionalValue {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["run_on", "mcp_integration_capability_ids"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.run_on.is_unset() {
            map.serialize_entry("run_on", &self.run_on)?;
        }
        if !self.mcp_integration_capability_ids.is_unset() {
            map.serialize_entry(
                "mcp_integration_capability_ids",
                &self.mcp_integration_capability_ids,
            )?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayBulkSyncMcpServerMappingsRequestMcpServersAdditionalValue {
    pub fn builder() -> GatewayBulkSyncMcpServerMappingsRequestMcpServersAdditionalValueBuilder {
        GatewayBulkSyncMcpServerMappingsRequestMcpServersAdditionalValueBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001723";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayBulkSyncMcpServerMappingsRequestMcpServersAdditionalValueBuilder {
    run_on: Optional<Vec<String>>,
    mcp_integration_capability_ids: Optional<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayBulkSyncMcpServerMappingsRequestMcpServersAdditionalValueBuilder {
    pub fn run_on(mut self, value: Optional<Vec<String>>) -> Self {
        self.run_on = value;
        self
    }
    pub fn mcp_integration_capability_ids(mut self, value: Optional<Vec<String>>) -> Self {
        self.mcp_integration_capability_ids = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayBulkSyncMcpServerMappingsRequestMcpServersAdditionalValue> {
        Ok(
            GatewayBulkSyncMcpServerMappingsRequestMcpServersAdditionalValue {
                run_on: self.run_on,
                mcp_integration_capability_ids: self.mcp_integration_capability_ids,
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayBulkSyncMcpServerMappingsRequestMcpServersAdditionalValue> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayBulkSyncMcpServerMappingsRequestMcpServersAdditionalValue::parse(value, mode)
    }
}
impl fmt::Debug for GatewayBulkSyncMcpServerMappingsRequestMcpServersAdditionalValueBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayBulkSyncMcpServerMappingsRequestMcpServersAdditionalValueBuilder([REDACTED])",
        )
    }
}
impl fmt::Debug for GatewayBulkSyncMcpServerMappingsRequestMcpServersAdditionalValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayBulkSyncMcpServerMappingsRequestMcpServersAdditionalValue([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001731`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayBulkSyncMcpServerMappingsResponse {
    #[serde(rename = "changed")]
    pub changed: bool,
    #[serde(rename = "added")]
    pub added: FiniteNumber,
    #[serde(rename = "updated")]
    pub updated: FiniteNumber,
    #[serde(rename = "removed")]
    pub removed: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayBulkSyncMcpServerMappingsResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["changed", "added", "updated", "removed"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("changed", &self.changed)?;
        map.serialize_entry("added", &self.added)?;
        map.serialize_entry("updated", &self.updated)?;
        map.serialize_entry("removed", &self.removed)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayBulkSyncMcpServerMappingsResponse {
    pub fn builder() -> GatewayBulkSyncMcpServerMappingsResponseBuilder {
        GatewayBulkSyncMcpServerMappingsResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001731";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayBulkSyncMcpServerMappingsResponseBuilder {
    changed: Option<bool>,
    added: Option<FiniteNumber>,
    updated: Option<FiniteNumber>,
    removed: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayBulkSyncMcpServerMappingsResponseBuilder {
    pub fn changed(mut self, value: bool) -> Self {
        self.changed = Some(value);
        self
    }
    pub fn added(mut self, value: FiniteNumber) -> Self {
        self.added = Some(value);
        self
    }
    pub fn updated(mut self, value: FiniteNumber) -> Self {
        self.updated = Some(value);
        self
    }
    pub fn removed(mut self, value: FiniteNumber) -> Self {
        self.removed = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayBulkSyncMcpServerMappingsResponse> {
        Ok(GatewayBulkSyncMcpServerMappingsResponse {
            changed: self
                .changed
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            added: self
                .added
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated: self
                .updated
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            removed: self
                .removed
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayBulkSyncMcpServerMappingsResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayBulkSyncMcpServerMappingsResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayBulkSyncMcpServerMappingsResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayBulkSyncMcpServerMappingsResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayBulkSyncMcpServerMappingsResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayBulkSyncMcpServerMappingsResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001828`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayCatalogAzureAIConfiguration {
    #[serde(rename = "azure_auth_mode")]
    pub azure_auth_mode: String,
    #[serde(rename = "azure_foundry_url")]
    pub azure_foundry_url: String,
    #[serde(rename = "azure_api_version", default)]
    pub azure_api_version: Optional<String>,
    #[serde(rename = "azure_deployment_name", default)]
    pub azure_deployment_name: Optional<String>,
    #[serde(rename = "azure_entra_tenant_id", default)]
    pub azure_entra_tenant_id: Optional<String>,
    #[serde(rename = "azure_entra_client_id", default)]
    pub azure_entra_client_id: Optional<String>,
    #[serde(rename = "azure_entra_client_secret", default)]
    pub azure_entra_client_secret: Optional<String>,
    #[serde(rename = "azure_managed_client_id", default)]
    pub azure_managed_client_id: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayCatalogAzureAIConfiguration {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "azure_auth_mode",
            "azure_foundry_url",
            "azure_api_version",
            "azure_deployment_name",
            "azure_entra_tenant_id",
            "azure_entra_client_id",
            "azure_entra_client_secret",
            "azure_managed_client_id",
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
        map.serialize_entry("azure_foundry_url", &self.azure_foundry_url)?;
        if !self.azure_api_version.is_unset() {
            map.serialize_entry("azure_api_version", &self.azure_api_version)?;
        }
        if !self.azure_deployment_name.is_unset() {
            map.serialize_entry("azure_deployment_name", &self.azure_deployment_name)?;
        }
        if !self.azure_entra_tenant_id.is_unset() {
            map.serialize_entry("azure_entra_tenant_id", &self.azure_entra_tenant_id)?;
        }
        if !self.azure_entra_client_id.is_unset() {
            map.serialize_entry("azure_entra_client_id", &self.azure_entra_client_id)?;
        }
        if !self.azure_entra_client_secret.is_unset() {
            map.serialize_entry("azure_entra_client_secret", &self.azure_entra_client_secret)?;
        }
        if !self.azure_managed_client_id.is_unset() {
            map.serialize_entry("azure_managed_client_id", &self.azure_managed_client_id)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayCatalogAzureAIConfiguration {
    pub fn builder() -> GatewayCatalogAzureAIConfigurationBuilder {
        GatewayCatalogAzureAIConfigurationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001828";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayCatalogAzureAIConfigurationBuilder {
    azure_auth_mode: Option<String>,
    azure_foundry_url: Option<String>,
    azure_api_version: Optional<String>,
    azure_deployment_name: Optional<String>,
    azure_entra_tenant_id: Optional<String>,
    azure_entra_client_id: Optional<String>,
    azure_entra_client_secret: Optional<String>,
    azure_managed_client_id: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayCatalogAzureAIConfigurationBuilder {
    pub fn azure_auth_mode(mut self, value: String) -> Self {
        self.azure_auth_mode = Some(value);
        self
    }
    pub fn azure_foundry_url(mut self, value: String) -> Self {
        self.azure_foundry_url = Some(value);
        self
    }
    pub fn azure_api_version(mut self, value: Optional<String>) -> Self {
        self.azure_api_version = value;
        self
    }
    pub fn azure_deployment_name(mut self, value: Optional<String>) -> Self {
        self.azure_deployment_name = value;
        self
    }
    pub fn azure_entra_tenant_id(mut self, value: Optional<String>) -> Self {
        self.azure_entra_tenant_id = value;
        self
    }
    pub fn azure_entra_client_id(mut self, value: Optional<String>) -> Self {
        self.azure_entra_client_id = value;
        self
    }
    pub fn azure_entra_client_secret(mut self, value: Optional<String>) -> Self {
        self.azure_entra_client_secret = value;
        self
    }
    pub fn azure_managed_client_id(mut self, value: Optional<String>) -> Self {
        self.azure_managed_client_id = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayCatalogAzureAIConfiguration> {
        Ok(GatewayCatalogAzureAIConfiguration {
            azure_auth_mode: self
                .azure_auth_mode
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            azure_foundry_url: self
                .azure_foundry_url
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            azure_api_version: self.azure_api_version,
            azure_deployment_name: self.azure_deployment_name,
            azure_entra_tenant_id: self.azure_entra_tenant_id,
            azure_entra_client_id: self.azure_entra_client_id,
            azure_entra_client_secret: self.azure_entra_client_secret,
            azure_managed_client_id: self.azure_managed_client_id,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayCatalogAzureAIConfiguration> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayCatalogAzureAIConfiguration::parse(value, mode)
    }
}
impl fmt::Debug for GatewayCatalogAzureAIConfigurationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCatalogAzureAIConfigurationBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayCatalogAzureAIConfiguration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCatalogAzureAIConfiguration([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001793`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayCatalogAzureOpenAIConfiguration {
    #[serde(rename = "azure_auth_mode")]
    pub azure_auth_mode: String,
    #[serde(rename = "azure_resource_name")]
    pub azure_resource_name: String,
    #[serde(rename = "azure_deployment_config")]
    pub azure_deployment_config: Vec<GatewayAzureDeploymentConfig>,
    #[serde(rename = "azure_entra_tenant_id", default)]
    pub azure_entra_tenant_id: Optional<String>,
    #[serde(rename = "azure_entra_client_id", default)]
    pub azure_entra_client_id: Optional<String>,
    #[serde(rename = "azure_entra_client_secret", default)]
    pub azure_entra_client_secret: Optional<String>,
    #[serde(rename = "azure_managed_client_id", default)]
    pub azure_managed_client_id: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayCatalogAzureOpenAIConfiguration {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "azure_auth_mode",
            "azure_resource_name",
            "azure_deployment_config",
            "azure_entra_tenant_id",
            "azure_entra_client_id",
            "azure_entra_client_secret",
            "azure_managed_client_id",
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
        map.serialize_entry("azure_resource_name", &self.azure_resource_name)?;
        map.serialize_entry("azure_deployment_config", &self.azure_deployment_config)?;
        if !self.azure_entra_tenant_id.is_unset() {
            map.serialize_entry("azure_entra_tenant_id", &self.azure_entra_tenant_id)?;
        }
        if !self.azure_entra_client_id.is_unset() {
            map.serialize_entry("azure_entra_client_id", &self.azure_entra_client_id)?;
        }
        if !self.azure_entra_client_secret.is_unset() {
            map.serialize_entry("azure_entra_client_secret", &self.azure_entra_client_secret)?;
        }
        if !self.azure_managed_client_id.is_unset() {
            map.serialize_entry("azure_managed_client_id", &self.azure_managed_client_id)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayCatalogAzureOpenAIConfiguration {
    pub fn builder() -> GatewayCatalogAzureOpenAIConfigurationBuilder {
        GatewayCatalogAzureOpenAIConfigurationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001793";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayCatalogAzureOpenAIConfigurationBuilder {
    azure_auth_mode: Option<String>,
    azure_resource_name: Option<String>,
    azure_deployment_config: Option<Vec<GatewayAzureDeploymentConfig>>,
    azure_entra_tenant_id: Optional<String>,
    azure_entra_client_id: Optional<String>,
    azure_entra_client_secret: Optional<String>,
    azure_managed_client_id: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayCatalogAzureOpenAIConfigurationBuilder {
    pub fn azure_auth_mode(mut self, value: String) -> Self {
        self.azure_auth_mode = Some(value);
        self
    }
    pub fn azure_resource_name(mut self, value: String) -> Self {
        self.azure_resource_name = Some(value);
        self
    }
    pub fn azure_deployment_config(mut self, value: Vec<GatewayAzureDeploymentConfig>) -> Self {
        self.azure_deployment_config = Some(value);
        self
    }
    pub fn azure_entra_tenant_id(mut self, value: Optional<String>) -> Self {
        self.azure_entra_tenant_id = value;
        self
    }
    pub fn azure_entra_client_id(mut self, value: Optional<String>) -> Self {
        self.azure_entra_client_id = value;
        self
    }
    pub fn azure_entra_client_secret(mut self, value: Optional<String>) -> Self {
        self.azure_entra_client_secret = value;
        self
    }
    pub fn azure_managed_client_id(mut self, value: Optional<String>) -> Self {
        self.azure_managed_client_id = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayCatalogAzureOpenAIConfiguration> {
        Ok(GatewayCatalogAzureOpenAIConfiguration {
            azure_auth_mode: self
                .azure_auth_mode
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            azure_resource_name: self
                .azure_resource_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            azure_deployment_config: self
                .azure_deployment_config
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            azure_entra_tenant_id: self.azure_entra_tenant_id,
            azure_entra_client_id: self.azure_entra_client_id,
            azure_entra_client_secret: self.azure_entra_client_secret,
            azure_managed_client_id: self.azure_managed_client_id,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayCatalogAzureOpenAIConfiguration> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayCatalogAzureOpenAIConfiguration::parse(value, mode)
    }
}
impl fmt::Debug for GatewayCatalogAzureOpenAIConfigurationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCatalogAzureOpenAIConfigurationBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayCatalogAzureOpenAIConfiguration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCatalogAzureOpenAIConfiguration([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001806`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayCatalogBedrockConfiguration {
    #[serde(rename = "aws_auth_type")]
    pub aws_auth_type: String,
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
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayCatalogBedrockConfiguration {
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayCatalogBedrockConfiguration {
    pub fn builder() -> GatewayCatalogBedrockConfigurationBuilder {
        GatewayCatalogBedrockConfigurationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001806";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayCatalogBedrockConfigurationBuilder {
    aws_auth_type: Option<String>,
    aws_region: Option<String>,
    aws_access_key_id: Optional<String>,
    aws_secret_access_key: Optional<String>,
    aws_role_arn: Optional<String>,
    aws_external_id: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayCatalogBedrockConfigurationBuilder {
    pub fn aws_auth_type(mut self, value: String) -> Self {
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
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayCatalogBedrockConfiguration> {
        Ok(GatewayCatalogBedrockConfiguration {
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
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayCatalogBedrockConfiguration> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayCatalogBedrockConfiguration::parse(value, mode)
    }
}
impl fmt::Debug for GatewayCatalogBedrockConfigurationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCatalogBedrockConfigurationBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayCatalogBedrockConfiguration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCatalogBedrockConfiguration([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001872`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayCatalogCortexConfiguration {
    #[serde(rename = "snowflake_account")]
    pub snowflake_account: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayCatalogCortexConfiguration {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["snowflake_account"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("snowflake_account", &self.snowflake_account)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayCatalogCortexConfiguration {
    pub fn builder() -> GatewayCatalogCortexConfigurationBuilder {
        GatewayCatalogCortexConfigurationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001872";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayCatalogCortexConfigurationBuilder {
    snowflake_account: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayCatalogCortexConfigurationBuilder {
    pub fn snowflake_account(mut self, value: String) -> Self {
        self.snowflake_account = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayCatalogCortexConfiguration> {
        Ok(GatewayCatalogCortexConfiguration {
            snowflake_account: self
                .snowflake_account
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayCatalogCortexConfiguration> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayCatalogCortexConfiguration::parse(value, mode)
    }
}
impl fmt::Debug for GatewayCatalogCortexConfigurationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCatalogCortexConfigurationBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayCatalogCortexConfiguration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCatalogCortexConfiguration([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001875`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayCatalogCustomHostConfiguration {
    #[serde(rename = "provider_auth_type", default)]
    pub provider_auth_type: Optional<String>,
    #[serde(rename = "custom_host", default)]
    pub custom_host: Optional<String>,
    #[serde(rename = "custom_headers", default)]
    pub custom_headers: Optional<GatewayCatalogCustomHostConfigurationCustomHeaders>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayCatalogCustomHostConfiguration {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["provider_auth_type", "custom_host", "custom_headers"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.provider_auth_type.is_unset() {
            map.serialize_entry("provider_auth_type", &self.provider_auth_type)?;
        }
        if !self.custom_host.is_unset() {
            map.serialize_entry("custom_host", &self.custom_host)?;
        }
        if !self.custom_headers.is_unset() {
            map.serialize_entry("custom_headers", &self.custom_headers)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayCatalogCustomHostConfiguration {
    pub fn builder() -> GatewayCatalogCustomHostConfigurationBuilder {
        GatewayCatalogCustomHostConfigurationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001875";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayCatalogCustomHostConfigurationBuilder {
    provider_auth_type: Optional<String>,
    custom_host: Optional<String>,
    custom_headers: Optional<GatewayCatalogCustomHostConfigurationCustomHeaders>,
    extensions: Extensions<JsonValue>,
}
impl GatewayCatalogCustomHostConfigurationBuilder {
    pub fn provider_auth_type(mut self, value: Optional<String>) -> Self {
        self.provider_auth_type = value;
        self
    }
    pub fn custom_host(mut self, value: Optional<String>) -> Self {
        self.custom_host = value;
        self
    }
    pub fn custom_headers(
        mut self,
        value: Optional<GatewayCatalogCustomHostConfigurationCustomHeaders>,
    ) -> Self {
        self.custom_headers = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayCatalogCustomHostConfiguration> {
        Ok(GatewayCatalogCustomHostConfiguration {
            provider_auth_type: self.provider_auth_type,
            custom_host: self.custom_host,
            custom_headers: self.custom_headers,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayCatalogCustomHostConfiguration> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayCatalogCustomHostConfiguration::parse(value, mode)
    }
}
impl fmt::Debug for GatewayCatalogCustomHostConfigurationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCatalogCustomHostConfigurationBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayCatalogCustomHostConfiguration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCatalogCustomHostConfiguration([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001882`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayCatalogCustomHostConfigurationCustomHeaders {
    #[serde(flatten)]
    pub extensions: Extensions<OpenValue<String>>,
}
impl Serialize for GatewayCatalogCustomHostConfigurationCustomHeaders {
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
impl GatewayCatalogCustomHostConfigurationCustomHeaders {
    pub fn builder() -> GatewayCatalogCustomHostConfigurationCustomHeadersBuilder {
        GatewayCatalogCustomHostConfigurationCustomHeadersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001882";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayCatalogCustomHostConfigurationCustomHeadersBuilder {
    extensions: Extensions<OpenValue<String>>,
}
impl GatewayCatalogCustomHostConfigurationCustomHeadersBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: OpenValue<String>) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayCatalogCustomHostConfigurationCustomHeaders> {
        Ok(GatewayCatalogCustomHostConfigurationCustomHeaders {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayCatalogCustomHostConfigurationCustomHeaders> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayCatalogCustomHostConfigurationCustomHeaders::parse(value, mode)
    }
}
impl fmt::Debug for GatewayCatalogCustomHostConfigurationCustomHeadersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCatalogCustomHostConfigurationCustomHeadersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayCatalogCustomHostConfigurationCustomHeaders {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCatalogCustomHostConfigurationCustomHeaders([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000224`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayCatalogGuardrailParameters {
    Variant1(GatewayJWTParameters),
    Variant2(GatewayModelWhitelistParameters),
    Variant3(GatewayRegexMatchParameters),
    Variant4(GatewaySentenceCountParameters),
    Variant5(GatewayWordCountParameters),
    Variant6(GatewayCharacterCountParameters),
    Variant7(GatewayJSONSchemaParameters),
    Variant8(GatewayJSONKeysParameters),
    Variant9(GatewayContainsParameters),
    Variant10(GatewayValidUrlsParameters),
    Variant11(GatewayContainsCodeParameters),
    Variant12(GatewayWebhookParameters),
    Variant13(GatewayEndsWithParameters),
    Variant14(GatewayUppercaseParameters),
    Variant15(GatewayRequiredMetadataKeysParameters),
    Variant16(GatewayAllowedRequestTypesParameters),
    Variant17(GatewaySydeGuardParameters),
    Variant18(GatewayAporiaParameters),
    Variant19(GatewayPillarScanParameters),
    Variant20(GatewayPatronusParameters),
    Variant21(GatewayPatronusCustomParameters),
    Variant22(GatewayPortkeyModerationParameters),
    Variant23(GatewayPortkeyLanguageParameters),
    Variant24(GatewayPortkeyPIIParameters),
    Variant25(GatewayMistralModerationParameters),
    Variant26(GatewayBedrockGuardParameters),
    Variant27(GatewayPromptfooParameters),
    Variant28(GatewayAcuvityScanParameters),
    Variant29(GatewayAzureContentSafetyParameters),
    Variant30(GatewayAzurePIIParameters),
    Variant31(GatewayPANWPrismaParameters),
    Variant32(GatewayBasicParameters),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayCatalogGuardrailParameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCatalogGuardrailParameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001868`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayCatalogHuggingFaceConfiguration {
    #[serde(rename = "huggingface_base_url", default)]
    pub huggingface_base_url: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayCatalogHuggingFaceConfiguration {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["huggingface_base_url"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.huggingface_base_url.is_unset() {
            map.serialize_entry("huggingface_base_url", &self.huggingface_base_url)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayCatalogHuggingFaceConfiguration {
    pub fn builder() -> GatewayCatalogHuggingFaceConfigurationBuilder {
        GatewayCatalogHuggingFaceConfigurationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001868";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayCatalogHuggingFaceConfigurationBuilder {
    huggingface_base_url: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayCatalogHuggingFaceConfigurationBuilder {
    pub fn huggingface_base_url(mut self, value: Optional<String>) -> Self {
        self.huggingface_base_url = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayCatalogHuggingFaceConfiguration> {
        Ok(GatewayCatalogHuggingFaceConfiguration {
            huggingface_base_url: self.huggingface_base_url,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayCatalogHuggingFaceConfiguration> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayCatalogHuggingFaceConfiguration::parse(value, mode)
    }
}
impl fmt::Debug for GatewayCatalogHuggingFaceConfigurationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCatalogHuggingFaceConfigurationBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayCatalogHuggingFaceConfiguration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCatalogHuggingFaceConfiguration([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001885`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayCatalogMcpConfiguration {
    #[serde(rename = "custom_headers", default)]
    pub custom_headers: Optional<GatewayCatalogMcpConfigurationCustomHeaders>,
    #[serde(rename = "passthrough_header", default)]
    pub passthrough_header: Optional<GatewayCatalogMcpConfigurationPassthroughHeader>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayCatalogMcpConfiguration {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["custom_headers", "passthrough_header"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.custom_headers.is_unset() {
            map.serialize_entry("custom_headers", &self.custom_headers)?;
        }
        if !self.passthrough_header.is_unset() {
            map.serialize_entry("passthrough_header", &self.passthrough_header)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayCatalogMcpConfiguration {
    pub fn builder() -> GatewayCatalogMcpConfigurationBuilder {
        GatewayCatalogMcpConfigurationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001885";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayCatalogMcpConfigurationBuilder {
    custom_headers: Optional<GatewayCatalogMcpConfigurationCustomHeaders>,
    passthrough_header: Optional<GatewayCatalogMcpConfigurationPassthroughHeader>,
    extensions: Extensions<JsonValue>,
}
impl GatewayCatalogMcpConfigurationBuilder {
    pub fn custom_headers(
        mut self,
        value: Optional<GatewayCatalogMcpConfigurationCustomHeaders>,
    ) -> Self {
        self.custom_headers = value;
        self
    }
    pub fn passthrough_header(
        mut self,
        value: Optional<GatewayCatalogMcpConfigurationPassthroughHeader>,
    ) -> Self {
        self.passthrough_header = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayCatalogMcpConfiguration> {
        Ok(GatewayCatalogMcpConfiguration {
            custom_headers: self.custom_headers,
            passthrough_header: self.passthrough_header,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayCatalogMcpConfiguration> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayCatalogMcpConfiguration::parse(value, mode)
    }
}
impl fmt::Debug for GatewayCatalogMcpConfigurationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCatalogMcpConfigurationBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayCatalogMcpConfiguration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCatalogMcpConfiguration([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001888`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayCatalogMcpConfigurationCustomHeaders {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayCatalogMcpConfigurationCustomHeaders {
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
impl GatewayCatalogMcpConfigurationCustomHeaders {
    pub fn builder() -> GatewayCatalogMcpConfigurationCustomHeadersBuilder {
        GatewayCatalogMcpConfigurationCustomHeadersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001888";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayCatalogMcpConfigurationCustomHeadersBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayCatalogMcpConfigurationCustomHeadersBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayCatalogMcpConfigurationCustomHeaders> {
        Ok(GatewayCatalogMcpConfigurationCustomHeaders {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayCatalogMcpConfigurationCustomHeaders> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayCatalogMcpConfigurationCustomHeaders::parse(value, mode)
    }
}
impl fmt::Debug for GatewayCatalogMcpConfigurationCustomHeadersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCatalogMcpConfigurationCustomHeadersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayCatalogMcpConfigurationCustomHeaders {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCatalogMcpConfigurationCustomHeaders([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001891`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayCatalogMcpConfigurationPassthroughHeader {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayCatalogMcpConfigurationPassthroughHeader {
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
impl GatewayCatalogMcpConfigurationPassthroughHeader {
    pub fn builder() -> GatewayCatalogMcpConfigurationPassthroughHeaderBuilder {
        GatewayCatalogMcpConfigurationPassthroughHeaderBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001891";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayCatalogMcpConfigurationPassthroughHeaderBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayCatalogMcpConfigurationPassthroughHeaderBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayCatalogMcpConfigurationPassthroughHeader> {
        Ok(GatewayCatalogMcpConfigurationPassthroughHeader {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayCatalogMcpConfigurationPassthroughHeader> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayCatalogMcpConfigurationPassthroughHeader::parse(value, mode)
    }
}
impl fmt::Debug for GatewayCatalogMcpConfigurationPassthroughHeaderBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCatalogMcpConfigurationPassthroughHeaderBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayCatalogMcpConfigurationPassthroughHeader {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCatalogMcpConfigurationPassthroughHeader([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001778`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayCatalogOpenAIConfiguration {
    #[serde(rename = "openai_organization", default)]
    pub openai_organization: Optional<String>,
    #[serde(rename = "openai_project", default)]
    pub openai_project: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayCatalogOpenAIConfiguration {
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
impl GatewayCatalogOpenAIConfiguration {
    pub fn builder() -> GatewayCatalogOpenAIConfigurationBuilder {
        GatewayCatalogOpenAIConfigurationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001778";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayCatalogOpenAIConfigurationBuilder {
    openai_organization: Optional<String>,
    openai_project: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayCatalogOpenAIConfigurationBuilder {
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
    pub fn build(self) -> crate::Result<GatewayCatalogOpenAIConfiguration> {
        Ok(GatewayCatalogOpenAIConfiguration {
            openai_organization: self.openai_organization,
            openai_project: self.openai_project,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayCatalogOpenAIConfiguration> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayCatalogOpenAIConfiguration::parse(value, mode)
    }
}
impl fmt::Debug for GatewayCatalogOpenAIConfigurationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCatalogOpenAIConfigurationBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayCatalogOpenAIConfiguration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCatalogOpenAIConfiguration([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007343`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayCatalogProvider {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "slug")]
    pub slug: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "status")]
    pub status: String,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "created_at", default)]
    pub created_at: Patch<String>,
    #[serde(rename = "last_updated_at", default)]
    pub last_updated_at: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayCatalogProvider {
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
            "last_updated_at",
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
        map.serialize_entry("slug", &self.slug)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("status", &self.status)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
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
impl GatewayCatalogProvider {
    pub fn builder() -> GatewayCatalogProviderBuilder {
        GatewayCatalogProviderBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007343";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayCatalogProviderBuilder {
    id: Option<String>,
    slug: Option<String>,
    name: Option<String>,
    status: Option<String>,
    description: Patch<String>,
    created_at: Patch<String>,
    last_updated_at: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayCatalogProviderBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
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
    pub fn status(mut self, value: String) -> Self {
        self.status = Some(value);
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn created_at(mut self, value: Patch<String>) -> Self {
        self.created_at = value;
        self
    }
    pub fn last_updated_at(mut self, value: Patch<String>) -> Self {
        self.last_updated_at = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayCatalogProvider> {
        Ok(GatewayCatalogProvider {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            slug: self
                .slug
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            created_at: self.created_at,
            last_updated_at: self.last_updated_at,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayCatalogProvider> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayCatalogProvider::parse(value, mode)
    }
}
impl fmt::Debug for GatewayCatalogProviderBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCatalogProviderBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayCatalogProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCatalogProvider([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001884`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayCatalogProviderConfiguration {
    Variant1(GatewayCatalogOpenAIConfiguration),
    Variant2(GatewayCatalogAzureOpenAIConfiguration),
    Variant3(GatewayCatalogBedrockConfiguration),
    Variant4(GatewayCatalogVertexAIConfiguration),
    Variant5(GatewayCatalogAzureAIConfiguration),
    Variant6(GatewayCatalogWorkersAIConfiguration),
    Variant7(GatewayCatalogSageMakerConfiguration),
    Variant8(GatewayCatalogHuggingFaceConfiguration),
    Variant9(GatewayCatalogCortexConfiguration),
    Variant10(GatewayCatalogCustomHostConfiguration),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayCatalogProviderConfiguration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCatalogProviderConfiguration([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001847`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayCatalogSageMakerConfiguration {
    #[serde(rename = "aws_auth_type")]
    pub aws_auth_type: String,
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
impl Serialize for GatewayCatalogSageMakerConfiguration {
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
impl GatewayCatalogSageMakerConfiguration {
    pub fn builder() -> GatewayCatalogSageMakerConfigurationBuilder {
        GatewayCatalogSageMakerConfigurationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001847";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayCatalogSageMakerConfigurationBuilder {
    aws_auth_type: Option<String>,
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
impl GatewayCatalogSageMakerConfigurationBuilder {
    pub fn aws_auth_type(mut self, value: String) -> Self {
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
    pub fn build(self) -> crate::Result<GatewayCatalogSageMakerConfiguration> {
        Ok(GatewayCatalogSageMakerConfiguration {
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
    ) -> crate::Result<GatewayCatalogSageMakerConfiguration> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayCatalogSageMakerConfiguration::parse(value, mode)
    }
}
impl fmt::Debug for GatewayCatalogSageMakerConfigurationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCatalogSageMakerConfigurationBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayCatalogSageMakerConfiguration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCatalogSageMakerConfiguration([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001981`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayCatalogSecretMapping {
    #[serde(rename = "target_field")]
    pub target_field: String,
    #[serde(rename = "secret_reference_id")]
    pub secret_reference_id: String,
    #[serde(rename = "secret_key", default)]
    pub secret_key: Patch<String>,
    #[serde(rename = "value_format", default)]
    pub value_format: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayCatalogSecretMapping {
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
impl GatewayCatalogSecretMapping {
    pub fn builder() -> GatewayCatalogSecretMappingBuilder {
        GatewayCatalogSecretMappingBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001981";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayCatalogSecretMappingBuilder {
    target_field: Option<String>,
    secret_reference_id: Option<String>,
    secret_key: Patch<String>,
    value_format: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayCatalogSecretMappingBuilder {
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
    pub fn value_format(mut self, value: Patch<String>) -> Self {
        self.value_format = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayCatalogSecretMapping> {
        Ok(GatewayCatalogSecretMapping {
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
    ) -> crate::Result<GatewayCatalogSecretMapping> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayCatalogSecretMapping::parse(value, mode)
    }
}
impl fmt::Debug for GatewayCatalogSecretMappingBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCatalogSecretMappingBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayCatalogSecretMapping {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCatalogSecretMapping([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001819`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayCatalogVertexAIConfiguration {
    #[serde(rename = "vertex_auth_type")]
    pub vertex_auth_type: String,
    #[serde(rename = "vertex_region")]
    pub vertex_region: String,
    #[serde(rename = "vertex_project_id", default)]
    pub vertex_project_id: Optional<String>,
    #[serde(rename = "vertex_service_account_json", default)]
    pub vertex_service_account_json:
        Optional<GatewayCatalogVertexAIConfigurationVertexServiceAccountJson>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayCatalogVertexAIConfiguration {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "vertex_auth_type",
            "vertex_region",
            "vertex_project_id",
            "vertex_service_account_json",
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
        map.serialize_entry("vertex_auth_type", &self.vertex_auth_type)?;
        map.serialize_entry("vertex_region", &self.vertex_region)?;
        if !self.vertex_project_id.is_unset() {
            map.serialize_entry("vertex_project_id", &self.vertex_project_id)?;
        }
        if !self.vertex_service_account_json.is_unset() {
            map.serialize_entry(
                "vertex_service_account_json",
                &self.vertex_service_account_json,
            )?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayCatalogVertexAIConfiguration {
    pub fn builder() -> GatewayCatalogVertexAIConfigurationBuilder {
        GatewayCatalogVertexAIConfigurationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001819";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayCatalogVertexAIConfigurationBuilder {
    vertex_auth_type: Option<String>,
    vertex_region: Option<String>,
    vertex_project_id: Optional<String>,
    vertex_service_account_json:
        Optional<GatewayCatalogVertexAIConfigurationVertexServiceAccountJson>,
    extensions: Extensions<JsonValue>,
}
impl GatewayCatalogVertexAIConfigurationBuilder {
    pub fn vertex_auth_type(mut self, value: String) -> Self {
        self.vertex_auth_type = Some(value);
        self
    }
    pub fn vertex_region(mut self, value: String) -> Self {
        self.vertex_region = Some(value);
        self
    }
    pub fn vertex_project_id(mut self, value: Optional<String>) -> Self {
        self.vertex_project_id = value;
        self
    }
    pub fn vertex_service_account_json(
        mut self,
        value: Optional<GatewayCatalogVertexAIConfigurationVertexServiceAccountJson>,
    ) -> Self {
        self.vertex_service_account_json = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayCatalogVertexAIConfiguration> {
        Ok(GatewayCatalogVertexAIConfiguration {
            vertex_auth_type: self
                .vertex_auth_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            vertex_region: self
                .vertex_region
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            vertex_project_id: self.vertex_project_id,
            vertex_service_account_json: self.vertex_service_account_json,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayCatalogVertexAIConfiguration> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayCatalogVertexAIConfiguration::parse(value, mode)
    }
}
impl fmt::Debug for GatewayCatalogVertexAIConfigurationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCatalogVertexAIConfigurationBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayCatalogVertexAIConfiguration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCatalogVertexAIConfiguration([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001826`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayCatalogVertexAIConfigurationVertexServiceAccountJson {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayCatalogVertexAIConfigurationVertexServiceAccountJson {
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
impl GatewayCatalogVertexAIConfigurationVertexServiceAccountJson {
    pub fn builder() -> GatewayCatalogVertexAIConfigurationVertexServiceAccountJsonBuilder {
        GatewayCatalogVertexAIConfigurationVertexServiceAccountJsonBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001826";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayCatalogVertexAIConfigurationVertexServiceAccountJsonBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayCatalogVertexAIConfigurationVertexServiceAccountJsonBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayCatalogVertexAIConfigurationVertexServiceAccountJson> {
        Ok(
            GatewayCatalogVertexAIConfigurationVertexServiceAccountJson {
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayCatalogVertexAIConfigurationVertexServiceAccountJson> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayCatalogVertexAIConfigurationVertexServiceAccountJson::parse(value, mode)
    }
}
impl fmt::Debug for GatewayCatalogVertexAIConfigurationVertexServiceAccountJsonBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayCatalogVertexAIConfigurationVertexServiceAccountJsonBuilder([REDACTED])",
        )
    }
}
impl fmt::Debug for GatewayCatalogVertexAIConfigurationVertexServiceAccountJson {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCatalogVertexAIConfigurationVertexServiceAccountJson([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001844`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayCatalogWorkersAIConfiguration {
    #[serde(rename = "workers_ai_account_id")]
    pub workers_ai_account_id: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayCatalogWorkersAIConfiguration {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["workers_ai_account_id"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("workers_ai_account_id", &self.workers_ai_account_id)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayCatalogWorkersAIConfiguration {
    pub fn builder() -> GatewayCatalogWorkersAIConfigurationBuilder {
        GatewayCatalogWorkersAIConfigurationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001844";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayCatalogWorkersAIConfigurationBuilder {
    workers_ai_account_id: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayCatalogWorkersAIConfigurationBuilder {
    pub fn workers_ai_account_id(mut self, value: String) -> Self {
        self.workers_ai_account_id = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayCatalogWorkersAIConfiguration> {
        Ok(GatewayCatalogWorkersAIConfiguration {
            workers_ai_account_id: self
                .workers_ai_account_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayCatalogWorkersAIConfiguration> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayCatalogWorkersAIConfiguration::parse(value, mode)
    }
}
impl fmt::Debug for GatewayCatalogWorkersAIConfigurationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCatalogWorkersAIConfigurationBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayCatalogWorkersAIConfiguration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCatalogWorkersAIConfiguration([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000263`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayCharacterCountParameters {
    #[serde(rename = "minCharacters", default)]
    pub min_characters: Optional<FiniteNumber>,
    #[serde(rename = "maxCharacters", default)]
    pub max_characters: Optional<FiniteNumber>,
    #[serde(rename = "not", default)]
    pub not: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayCharacterCountParameters {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["minCharacters", "maxCharacters", "not"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.min_characters.is_unset() {
            map.serialize_entry("minCharacters", &self.min_characters)?;
        }
        if !self.max_characters.is_unset() {
            map.serialize_entry("maxCharacters", &self.max_characters)?;
        }
        if !self.not.is_unset() {
            map.serialize_entry("not", &self.not)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayCharacterCountParameters {
    pub fn builder() -> GatewayCharacterCountParametersBuilder {
        GatewayCharacterCountParametersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000263";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayCharacterCountParametersBuilder {
    min_characters: Optional<FiniteNumber>,
    max_characters: Optional<FiniteNumber>,
    not: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayCharacterCountParametersBuilder {
    pub fn min_characters(mut self, value: Optional<FiniteNumber>) -> Self {
        self.min_characters = value;
        self
    }
    pub fn max_characters(mut self, value: Optional<FiniteNumber>) -> Self {
        self.max_characters = value;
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
    pub fn build(self) -> crate::Result<GatewayCharacterCountParameters> {
        Ok(GatewayCharacterCountParameters {
            min_characters: self.min_characters,
            max_characters: self.max_characters,
            not: self.not,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayCharacterCountParameters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayCharacterCountParameters::parse(value, mode)
    }
}
impl fmt::Debug for GatewayCharacterCountParametersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCharacterCountParametersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayCharacterCountParameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCharacterCountParameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006657`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayChartRecord {
    #[serde(rename = "x")]
    pub x: String,
    #[serde(rename = "y")]
    pub y: FiniteNumber,
    #[serde(rename = "avg", default)]
    pub avg: Optional<FiniteNumber>,
    #[serde(rename = "llm_count", default)]
    pub llm_count: Optional<FiniteNumber>,
    #[serde(rename = "mcp_count", default)]
    pub mcp_count: Optional<FiniteNumber>,
    #[serde(rename = "a2a_count", default)]
    pub a2a_count: Optional<FiniteNumber>,
    #[serde(rename = "llm_error_count", default)]
    pub llm_error_count: Optional<FiniteNumber>,
    #[serde(rename = "mcp_error_count", default)]
    pub mcp_error_count: Optional<FiniteNumber>,
    #[serde(rename = "a2a_error_count", default)]
    pub a2a_error_count: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayChartRecord {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "x",
            "y",
            "avg",
            "llm_count",
            "mcp_count",
            "a2a_count",
            "llm_error_count",
            "mcp_error_count",
            "a2a_error_count",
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
        map.serialize_entry("x", &self.x)?;
        map.serialize_entry("y", &self.y)?;
        if !self.avg.is_unset() {
            map.serialize_entry("avg", &self.avg)?;
        }
        if !self.llm_count.is_unset() {
            map.serialize_entry("llm_count", &self.llm_count)?;
        }
        if !self.mcp_count.is_unset() {
            map.serialize_entry("mcp_count", &self.mcp_count)?;
        }
        if !self.a2a_count.is_unset() {
            map.serialize_entry("a2a_count", &self.a2a_count)?;
        }
        if !self.llm_error_count.is_unset() {
            map.serialize_entry("llm_error_count", &self.llm_error_count)?;
        }
        if !self.mcp_error_count.is_unset() {
            map.serialize_entry("mcp_error_count", &self.mcp_error_count)?;
        }
        if !self.a2a_error_count.is_unset() {
            map.serialize_entry("a2a_error_count", &self.a2a_error_count)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayChartRecord {
    pub fn builder() -> GatewayChartRecordBuilder {
        GatewayChartRecordBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006657";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayChartRecordBuilder {
    x: Option<String>,
    y: Option<FiniteNumber>,
    avg: Optional<FiniteNumber>,
    llm_count: Optional<FiniteNumber>,
    mcp_count: Optional<FiniteNumber>,
    a2a_count: Optional<FiniteNumber>,
    llm_error_count: Optional<FiniteNumber>,
    mcp_error_count: Optional<FiniteNumber>,
    a2a_error_count: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayChartRecordBuilder {
    pub fn x(mut self, value: String) -> Self {
        self.x = Some(value);
        self
    }
    pub fn y(mut self, value: FiniteNumber) -> Self {
        self.y = Some(value);
        self
    }
    pub fn avg(mut self, value: Optional<FiniteNumber>) -> Self {
        self.avg = value;
        self
    }
    pub fn llm_count(mut self, value: Optional<FiniteNumber>) -> Self {
        self.llm_count = value;
        self
    }
    pub fn mcp_count(mut self, value: Optional<FiniteNumber>) -> Self {
        self.mcp_count = value;
        self
    }
    pub fn a2a_count(mut self, value: Optional<FiniteNumber>) -> Self {
        self.a2a_count = value;
        self
    }
    pub fn llm_error_count(mut self, value: Optional<FiniteNumber>) -> Self {
        self.llm_error_count = value;
        self
    }
    pub fn mcp_error_count(mut self, value: Optional<FiniteNumber>) -> Self {
        self.mcp_error_count = value;
        self
    }
    pub fn a2a_error_count(mut self, value: Optional<FiniteNumber>) -> Self {
        self.a2a_error_count = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayChartRecord> {
        Ok(GatewayChartRecord {
            x: self
                .x
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            y: self
                .y
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            avg: self.avg,
            llm_count: self.llm_count,
            mcp_count: self.mcp_count,
            a2a_count: self.a2a_count,
            llm_error_count: self.llm_error_count,
            mcp_error_count: self.mcp_error_count,
            a2a_error_count: self.a2a_error_count,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayChartRecord> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayChartRecord::parse(value, mode)
    }
}
impl fmt::Debug for GatewayChartRecordBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayChartRecordBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayChartRecord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayChartRecord([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001065`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayCondition {
    #[serde(rename = "key")]
    pub key: String,
    #[serde(rename = "value")]
    pub value: GatewayConditionValue,
    #[serde(rename = "excludes", default)]
    pub excludes: Optional<GatewayConditionExcludes>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayCondition {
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
impl GatewayCondition {
    pub fn builder() -> GatewayConditionBuilder {
        GatewayConditionBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001065";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayConditionBuilder {
    key: Option<String>,
    value: Option<GatewayConditionValue>,
    excludes: Optional<GatewayConditionExcludes>,
    extensions: Extensions<JsonValue>,
}
impl GatewayConditionBuilder {
    pub fn key(mut self, value: String) -> Self {
        self.key = Some(value);
        self
    }
    pub fn value(mut self, value: GatewayConditionValue) -> Self {
        self.value = Some(value);
        self
    }
    pub fn excludes(mut self, value: Optional<GatewayConditionExcludes>) -> Self {
        self.excludes = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayCondition> {
        Ok(GatewayCondition {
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
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<GatewayCondition> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayCondition::parse(value, mode)
    }
}
impl fmt::Debug for GatewayConditionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayConditionBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayCondition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCondition([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001073`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayConditionExcludes {
    Variant1(String),
    Variant2(Vec<String>),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayConditionExcludes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayConditionExcludes([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001068`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayConditionValue {
    Variant1(String),
    Variant2(Vec<String>),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayConditionValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayConditionValue([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007053`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayConfig {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "slug")]
    pub slug: String,
    #[serde(rename = "organisation_id")]
    pub organisation_id: String,
    #[serde(rename = "is_default")]
    pub is_default: FiniteNumber,
    #[serde(rename = "status")]
    pub status: String,
    #[serde(rename = "owner_id")]
    pub owner_id: String,
    #[serde(rename = "updated_by")]
    pub updated_by: String,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "last_updated_at")]
    pub last_updated_at: String,
    #[serde(rename = "workspace_id")]
    pub workspace_id: String,
    #[serde(rename = "object")]
    pub object: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayConfig {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "name",
            "slug",
            "organisation_id",
            "is_default",
            "status",
            "owner_id",
            "updated_by",
            "created_at",
            "last_updated_at",
            "workspace_id",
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
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("slug", &self.slug)?;
        map.serialize_entry("organisation_id", &self.organisation_id)?;
        map.serialize_entry("is_default", &self.is_default)?;
        map.serialize_entry("status", &self.status)?;
        map.serialize_entry("owner_id", &self.owner_id)?;
        map.serialize_entry("updated_by", &self.updated_by)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("last_updated_at", &self.last_updated_at)?;
        map.serialize_entry("workspace_id", &self.workspace_id)?;
        map.serialize_entry("object", &self.object)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayConfig {
    pub fn builder() -> GatewayConfigBuilder {
        GatewayConfigBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007053";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayConfigBuilder {
    id: Option<String>,
    name: Option<String>,
    slug: Option<String>,
    organisation_id: Option<String>,
    is_default: Option<FiniteNumber>,
    status: Option<String>,
    owner_id: Option<String>,
    updated_by: Option<String>,
    created_at: Option<String>,
    last_updated_at: Option<String>,
    workspace_id: Option<String>,
    object: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayConfigBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn slug(mut self, value: String) -> Self {
        self.slug = Some(value);
        self
    }
    pub fn organisation_id(mut self, value: String) -> Self {
        self.organisation_id = Some(value);
        self
    }
    pub fn is_default(mut self, value: FiniteNumber) -> Self {
        self.is_default = Some(value);
        self
    }
    pub fn status(mut self, value: String) -> Self {
        self.status = Some(value);
        self
    }
    pub fn owner_id(mut self, value: String) -> Self {
        self.owner_id = Some(value);
        self
    }
    pub fn updated_by(mut self, value: String) -> Self {
        self.updated_by = Some(value);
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
    pub fn workspace_id(mut self, value: String) -> Self {
        self.workspace_id = Some(value);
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
    pub fn build(self) -> crate::Result<GatewayConfig> {
        Ok(GatewayConfig {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            slug: self
                .slug
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            organisation_id: self
                .organisation_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            is_default: self
                .is_default
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            owner_id: self
                .owner_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated_by: self
                .updated_by
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            last_updated_at: self
                .last_updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            workspace_id: self
                .workspace_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<GatewayConfig> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayConfig::parse(value, mode)
    }
}
impl fmt::Debug for GatewayConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayConfig([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006223`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayConfigCacheMode(String);
impl GatewayConfigCacheMode {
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
impl fmt::Debug for GatewayConfigCacheMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayConfigCacheMode([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006210`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayConfigCreateRequest {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "workspace_id")]
    pub workspace_id: String,
    #[serde(rename = "config")]
    pub config: GatewayRoutingConfig,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayConfigCreateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "workspace_id", "config"];
        if self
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
        map.serialize_entry("workspace_id", &self.workspace_id)?;
        map.serialize_entry("config", &self.config)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayConfigCreateRequest {
    pub fn builder() -> GatewayConfigCreateRequestBuilder {
        GatewayConfigCreateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006210";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayConfigCreateRequestBuilder {
    name: Option<String>,
    workspace_id: Option<String>,
    config: Option<GatewayRoutingConfig>,
    extensions: Extensions<JsonValue>,
}
impl GatewayConfigCreateRequestBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn workspace_id(mut self, value: String) -> Self {
        self.workspace_id = Some(value);
        self
    }
    pub fn config(mut self, value: GatewayRoutingConfig) -> Self {
        self.config = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayConfigCreateRequest> {
        Ok(GatewayConfigCreateRequest {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            workspace_id: self
                .workspace_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            config: self
                .config
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayConfigCreateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayConfigCreateRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayConfigCreateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayConfigCreateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayConfigCreateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayConfigCreateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007099`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayConfigCreateResponse {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "version_id")]
    pub version_id: String,
    #[serde(rename = "slug")]
    pub slug: String,
    #[serde(rename = "object")]
    pub object: String,
    #[serde(rename = "success", default)]
    pub success: Optional<bool>,
    #[serde(rename = "data", default)]
    pub data: Optional<GatewayConfigCreateResponseData>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayConfigCreateResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "version_id", "slug", "object", "success", "data"];
        if self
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
        map.serialize_entry("version_id", &self.version_id)?;
        map.serialize_entry("slug", &self.slug)?;
        map.serialize_entry("object", &self.object)?;
        if !self.success.is_unset() {
            map.serialize_entry("success", &self.success)?;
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
impl GatewayConfigCreateResponse {
    pub fn builder() -> GatewayConfigCreateResponseBuilder {
        GatewayConfigCreateResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007099";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayConfigCreateResponseBuilder {
    id: Option<String>,
    version_id: Option<String>,
    slug: Option<String>,
    object: Option<String>,
    success: Optional<bool>,
    data: Optional<GatewayConfigCreateResponseData>,
    extensions: Extensions<JsonValue>,
}
impl GatewayConfigCreateResponseBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn version_id(mut self, value: String) -> Self {
        self.version_id = Some(value);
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
    pub fn success(mut self, value: Optional<bool>) -> Self {
        self.success = value;
        self
    }
    pub fn data(mut self, value: Optional<GatewayConfigCreateResponseData>) -> Self {
        self.data = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayConfigCreateResponse> {
        Ok(GatewayConfigCreateResponse {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            version_id: self
                .version_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            slug: self
                .slug
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            success: self.success,
            data: self.data,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayConfigCreateResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayConfigCreateResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayConfigCreateResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayConfigCreateResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayConfigCreateResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayConfigCreateResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007108`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayConfigCreateResponseData {
    #[serde(rename = "id", default)]
    pub id: Optional<String>,
    #[serde(rename = "version_id", default)]
    pub version_id: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayConfigCreateResponseData {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "version_id"];
        if self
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
        if !self.version_id.is_unset() {
            map.serialize_entry("version_id", &self.version_id)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayConfigCreateResponseData {
    pub fn builder() -> GatewayConfigCreateResponseDataBuilder {
        GatewayConfigCreateResponseDataBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007108";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayConfigCreateResponseDataBuilder {
    id: Optional<String>,
    version_id: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayConfigCreateResponseDataBuilder {
    pub fn id(mut self, value: Optional<String>) -> Self {
        self.id = value;
        self
    }
    pub fn version_id(mut self, value: Optional<String>) -> Self {
        self.version_id = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayConfigCreateResponseData> {
        Ok(GatewayConfigCreateResponseData {
            id: self.id,
            version_id: self.version_id,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayConfigCreateResponseData> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayConfigCreateResponseData::parse(value, mode)
    }
}
impl fmt::Debug for GatewayConfigCreateResponseDataBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayConfigCreateResponseDataBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayConfigCreateResponseData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayConfigCreateResponseData([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007076`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayConfigDetail {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "slug")]
    pub slug: String,
    #[serde(rename = "organisation_id")]
    pub organisation_id: String,
    #[serde(rename = "is_default")]
    pub is_default: FiniteNumber,
    #[serde(rename = "status")]
    pub status: String,
    #[serde(rename = "owner_id")]
    pub owner_id: String,
    #[serde(rename = "updated_by")]
    pub updated_by: String,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "last_updated_at")]
    pub last_updated_at: String,
    #[serde(rename = "workspace_id")]
    pub workspace_id: String,
    #[serde(rename = "object")]
    pub object: String,
    #[serde(rename = "config")]
    pub config: String,
    #[serde(rename = "format")]
    pub format: String,
    #[serde(rename = "type")]
    pub r#type: String,
    #[serde(rename = "version_id")]
    pub version_id: String,
    #[serde(rename = "success", default)]
    pub success: Optional<bool>,
    #[serde(rename = "data", default)]
    pub data: Optional<GatewayConfigDetailData>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayConfigDetail {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "name",
            "slug",
            "organisation_id",
            "is_default",
            "status",
            "owner_id",
            "updated_by",
            "created_at",
            "last_updated_at",
            "workspace_id",
            "object",
            "config",
            "format",
            "type",
            "version_id",
            "success",
            "data",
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
        map.serialize_entry("slug", &self.slug)?;
        map.serialize_entry("organisation_id", &self.organisation_id)?;
        map.serialize_entry("is_default", &self.is_default)?;
        map.serialize_entry("status", &self.status)?;
        map.serialize_entry("owner_id", &self.owner_id)?;
        map.serialize_entry("updated_by", &self.updated_by)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("last_updated_at", &self.last_updated_at)?;
        map.serialize_entry("workspace_id", &self.workspace_id)?;
        map.serialize_entry("object", &self.object)?;
        map.serialize_entry("config", &self.config)?;
        map.serialize_entry("format", &self.format)?;
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("version_id", &self.version_id)?;
        if !self.success.is_unset() {
            map.serialize_entry("success", &self.success)?;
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
impl GatewayConfigDetail {
    pub fn builder() -> GatewayConfigDetailBuilder {
        GatewayConfigDetailBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007076";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayConfigDetailBuilder {
    id: Option<String>,
    name: Option<String>,
    slug: Option<String>,
    organisation_id: Option<String>,
    is_default: Option<FiniteNumber>,
    status: Option<String>,
    owner_id: Option<String>,
    updated_by: Option<String>,
    created_at: Option<String>,
    last_updated_at: Option<String>,
    workspace_id: Option<String>,
    object: Option<String>,
    config: Option<String>,
    format: Option<String>,
    r#type: Option<String>,
    version_id: Option<String>,
    success: Optional<bool>,
    data: Optional<GatewayConfigDetailData>,
    extensions: Extensions<JsonValue>,
}
impl GatewayConfigDetailBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn slug(mut self, value: String) -> Self {
        self.slug = Some(value);
        self
    }
    pub fn organisation_id(mut self, value: String) -> Self {
        self.organisation_id = Some(value);
        self
    }
    pub fn is_default(mut self, value: FiniteNumber) -> Self {
        self.is_default = Some(value);
        self
    }
    pub fn status(mut self, value: String) -> Self {
        self.status = Some(value);
        self
    }
    pub fn owner_id(mut self, value: String) -> Self {
        self.owner_id = Some(value);
        self
    }
    pub fn updated_by(mut self, value: String) -> Self {
        self.updated_by = Some(value);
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
    pub fn workspace_id(mut self, value: String) -> Self {
        self.workspace_id = Some(value);
        self
    }
    pub fn object(mut self, value: String) -> Self {
        self.object = Some(value);
        self
    }
    pub fn config(mut self, value: String) -> Self {
        self.config = Some(value);
        self
    }
    pub fn format(mut self, value: String) -> Self {
        self.format = Some(value);
        self
    }
    pub fn r#type(mut self, value: String) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn version_id(mut self, value: String) -> Self {
        self.version_id = Some(value);
        self
    }
    pub fn success(mut self, value: Optional<bool>) -> Self {
        self.success = value;
        self
    }
    pub fn data(mut self, value: Optional<GatewayConfigDetailData>) -> Self {
        self.data = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayConfigDetail> {
        Ok(GatewayConfigDetail {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            slug: self
                .slug
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            organisation_id: self
                .organisation_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            is_default: self
                .is_default
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            owner_id: self
                .owner_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated_by: self
                .updated_by
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            last_updated_at: self
                .last_updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            workspace_id: self
                .workspace_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            config: self
                .config
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            format: self
                .format
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            version_id: self
                .version_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            success: self.success,
            data: self.data,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayConfigDetail> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayConfigDetail::parse(value, mode)
    }
}
impl fmt::Debug for GatewayConfigDetailBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayConfigDetailBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayConfigDetail {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayConfigDetail([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007084`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayConfigDetailData {
    #[serde(rename = "config", default)]
    pub config: Optional<GatewayRoutingConfig>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayConfigDetailData {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["config"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.config.is_unset() {
            map.serialize_entry("config", &self.config)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayConfigDetailData {
    pub fn builder() -> GatewayConfigDetailDataBuilder {
        GatewayConfigDetailDataBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007084";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayConfigDetailDataBuilder {
    config: Optional<GatewayRoutingConfig>,
    extensions: Extensions<JsonValue>,
}
impl GatewayConfigDetailDataBuilder {
    pub fn config(mut self, value: Optional<GatewayRoutingConfig>) -> Self {
        self.config = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayConfigDetailData> {
        Ok(GatewayConfigDetailData {
            config: self.config,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayConfigDetailData> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayConfigDetailData::parse(value, mode)
    }
}
impl fmt::Debug for GatewayConfigDetailDataBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayConfigDetailDataBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayConfigDetailData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayConfigDetailData([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006228`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayConfigStrategy(String);
impl GatewayConfigStrategy {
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
impl fmt::Debug for GatewayConfigStrategy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayConfigStrategy([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006240`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayConfigUpdateRequest {
    #[serde(rename = "name", default)]
    pub name: Optional<String>,
    #[serde(rename = "workspace_id", default)]
    pub workspace_id: Optional<String>,
    #[serde(rename = "config", default)]
    pub config: Optional<GatewayRoutingConfig>,
    #[serde(rename = "status", default)]
    pub status: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayConfigUpdateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "workspace_id", "config", "status"];
        if self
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
        if !self.workspace_id.is_unset() {
            map.serialize_entry("workspace_id", &self.workspace_id)?;
        }
        if !self.config.is_unset() {
            map.serialize_entry("config", &self.config)?;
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
impl GatewayConfigUpdateRequest {
    pub fn builder() -> GatewayConfigUpdateRequestBuilder {
        GatewayConfigUpdateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006240";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayConfigUpdateRequestBuilder {
    name: Optional<String>,
    workspace_id: Optional<String>,
    config: Optional<GatewayRoutingConfig>,
    status: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayConfigUpdateRequestBuilder {
    pub fn name(mut self, value: Optional<String>) -> Self {
        self.name = value;
        self
    }
    pub fn workspace_id(mut self, value: Optional<String>) -> Self {
        self.workspace_id = value;
        self
    }
    pub fn config(mut self, value: Optional<GatewayRoutingConfig>) -> Self {
        self.config = value;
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
    pub fn build(self) -> crate::Result<GatewayConfigUpdateRequest> {
        Ok(GatewayConfigUpdateRequest {
            name: self.name,
            workspace_id: self.workspace_id,
            config: self.config,
            status: self.status,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayConfigUpdateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayConfigUpdateRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayConfigUpdateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayConfigUpdateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayConfigUpdateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayConfigUpdateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007087`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayConfigVersion {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "slug")]
    pub slug: String,
    #[serde(rename = "organisation_id")]
    pub organisation_id: String,
    #[serde(rename = "is_default")]
    pub is_default: FiniteNumber,
    #[serde(rename = "status")]
    pub status: String,
    #[serde(rename = "owner_id")]
    pub owner_id: String,
    #[serde(rename = "updated_by")]
    pub updated_by: String,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "last_updated_at")]
    pub last_updated_at: String,
    #[serde(rename = "workspace_id")]
    pub workspace_id: String,
    #[serde(rename = "object")]
    pub object: String,
    #[serde(rename = "config")]
    pub config: String,
    #[serde(rename = "format")]
    pub format: String,
    #[serde(rename = "type")]
    pub r#type: String,
    #[serde(rename = "version_id")]
    pub version_id: String,
    #[serde(rename = "success", default)]
    pub success: Optional<bool>,
    #[serde(rename = "data", default)]
    pub data: Optional<GatewayConfigDetailData>,
    #[serde(rename = "version_created_at")]
    pub version_created_at: String,
    #[serde(rename = "version_owner_id")]
    pub version_owner_id: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayConfigVersion {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "name",
            "slug",
            "organisation_id",
            "is_default",
            "status",
            "owner_id",
            "updated_by",
            "created_at",
            "last_updated_at",
            "workspace_id",
            "object",
            "config",
            "format",
            "type",
            "version_id",
            "success",
            "data",
            "version_created_at",
            "version_owner_id",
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
        map.serialize_entry("slug", &self.slug)?;
        map.serialize_entry("organisation_id", &self.organisation_id)?;
        map.serialize_entry("is_default", &self.is_default)?;
        map.serialize_entry("status", &self.status)?;
        map.serialize_entry("owner_id", &self.owner_id)?;
        map.serialize_entry("updated_by", &self.updated_by)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("last_updated_at", &self.last_updated_at)?;
        map.serialize_entry("workspace_id", &self.workspace_id)?;
        map.serialize_entry("object", &self.object)?;
        map.serialize_entry("config", &self.config)?;
        map.serialize_entry("format", &self.format)?;
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("version_id", &self.version_id)?;
        if !self.success.is_unset() {
            map.serialize_entry("success", &self.success)?;
        }
        if !self.data.is_unset() {
            map.serialize_entry("data", &self.data)?;
        }
        map.serialize_entry("version_created_at", &self.version_created_at)?;
        map.serialize_entry("version_owner_id", &self.version_owner_id)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayConfigVersion {
    pub fn builder() -> GatewayConfigVersionBuilder {
        GatewayConfigVersionBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007087";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayConfigVersionBuilder {
    id: Option<String>,
    name: Option<String>,
    slug: Option<String>,
    organisation_id: Option<String>,
    is_default: Option<FiniteNumber>,
    status: Option<String>,
    owner_id: Option<String>,
    updated_by: Option<String>,
    created_at: Option<String>,
    last_updated_at: Option<String>,
    workspace_id: Option<String>,
    object: Option<String>,
    config: Option<String>,
    format: Option<String>,
    r#type: Option<String>,
    version_id: Option<String>,
    success: Optional<bool>,
    data: Optional<GatewayConfigDetailData>,
    version_created_at: Option<String>,
    version_owner_id: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayConfigVersionBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn slug(mut self, value: String) -> Self {
        self.slug = Some(value);
        self
    }
    pub fn organisation_id(mut self, value: String) -> Self {
        self.organisation_id = Some(value);
        self
    }
    pub fn is_default(mut self, value: FiniteNumber) -> Self {
        self.is_default = Some(value);
        self
    }
    pub fn status(mut self, value: String) -> Self {
        self.status = Some(value);
        self
    }
    pub fn owner_id(mut self, value: String) -> Self {
        self.owner_id = Some(value);
        self
    }
    pub fn updated_by(mut self, value: String) -> Self {
        self.updated_by = Some(value);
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
    pub fn workspace_id(mut self, value: String) -> Self {
        self.workspace_id = Some(value);
        self
    }
    pub fn object(mut self, value: String) -> Self {
        self.object = Some(value);
        self
    }
    pub fn config(mut self, value: String) -> Self {
        self.config = Some(value);
        self
    }
    pub fn format(mut self, value: String) -> Self {
        self.format = Some(value);
        self
    }
    pub fn r#type(mut self, value: String) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn version_id(mut self, value: String) -> Self {
        self.version_id = Some(value);
        self
    }
    pub fn success(mut self, value: Optional<bool>) -> Self {
        self.success = value;
        self
    }
    pub fn data(mut self, value: Optional<GatewayConfigDetailData>) -> Self {
        self.data = value;
        self
    }
    pub fn version_created_at(mut self, value: String) -> Self {
        self.version_created_at = Some(value);
        self
    }
    pub fn version_owner_id(mut self, value: String) -> Self {
        self.version_owner_id = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayConfigVersion> {
        Ok(GatewayConfigVersion {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            slug: self
                .slug
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            organisation_id: self
                .organisation_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            is_default: self
                .is_default
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            owner_id: self
                .owner_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated_by: self
                .updated_by
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            last_updated_at: self
                .last_updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            workspace_id: self
                .workspace_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            config: self
                .config
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            format: self
                .format
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            version_id: self
                .version_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            success: self.success,
            data: self.data,
            version_created_at: self
                .version_created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            version_owner_id: self
                .version_owner_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayConfigVersion> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayConfigVersion::parse(value, mode)
    }
}
impl fmt::Debug for GatewayConfigVersionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayConfigVersionBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayConfigVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayConfigVersion([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000293`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayContainsCodeParameters {
    #[serde(rename = "format")]
    pub format: String,
    #[serde(rename = "not", default)]
    pub not: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayContainsCodeParameters {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["format", "not"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("format", &self.format)?;
        if !self.not.is_unset() {
            map.serialize_entry("not", &self.not)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayContainsCodeParameters {
    pub fn builder() -> GatewayContainsCodeParametersBuilder {
        GatewayContainsCodeParametersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000293";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayContainsCodeParametersBuilder {
    format: Option<String>,
    not: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayContainsCodeParametersBuilder {
    pub fn format(mut self, value: String) -> Self {
        self.format = Some(value);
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
    pub fn build(self) -> crate::Result<GatewayContainsCodeParameters> {
        Ok(GatewayContainsCodeParameters {
            format: self
                .format
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            not: self.not,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayContainsCodeParameters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayContainsCodeParameters::parse(value, mode)
    }
}
impl fmt::Debug for GatewayContainsCodeParametersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayContainsCodeParametersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayContainsCodeParameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayContainsCodeParameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000282`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayContainsParameters {
    #[serde(rename = "words")]
    pub words: Vec<String>,
    #[serde(rename = "operator")]
    pub operator: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayContainsParameters {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["words", "operator"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("words", &self.words)?;
        map.serialize_entry("operator", &self.operator)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayContainsParameters {
    pub fn builder() -> GatewayContainsParametersBuilder {
        GatewayContainsParametersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000282";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayContainsParametersBuilder {
    words: Option<Vec<String>>,
    operator: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayContainsParametersBuilder {
    pub fn words(mut self, value: Vec<String>) -> Self {
        self.words = Some(value);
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
    pub fn build(self) -> crate::Result<GatewayContainsParameters> {
        Ok(GatewayContainsParameters {
            words: self
                .words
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
    ) -> crate::Result<GatewayContainsParameters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayContainsParameters::parse(value, mode)
    }
}
impl fmt::Debug for GatewayContainsParametersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayContainsParametersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayContainsParameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayContainsParameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006623`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayCortexConfiguration {
    #[serde(rename = "snowflake_account")]
    pub snowflake_account: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayCortexConfiguration {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["snowflake_account"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("snowflake_account", &self.snowflake_account)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayCortexConfiguration {
    pub fn builder() -> GatewayCortexConfigurationBuilder {
        GatewayCortexConfigurationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006623";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayCortexConfigurationBuilder {
    snowflake_account: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayCortexConfigurationBuilder {
    pub fn snowflake_account(mut self, value: String) -> Self {
        self.snowflake_account = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayCortexConfiguration> {
        Ok(GatewayCortexConfiguration {
            snowflake_account: self
                .snowflake_account
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayCortexConfiguration> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayCortexConfiguration::parse(value, mode)
    }
}
impl fmt::Debug for GatewayCortexConfigurationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCortexConfigurationBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayCortexConfiguration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCortexConfiguration([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001166`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayCreatePolicyResponse {
    #[serde(rename = "id", default)]
    pub id: Optional<String>,
    #[serde(rename = "object", default)]
    pub object: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayCreatePolicyResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "object"];
        if self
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
        if !self.object.is_unset() {
            map.serialize_entry("object", &self.object)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayCreatePolicyResponse {
    pub fn builder() -> GatewayCreatePolicyResponseBuilder {
        GatewayCreatePolicyResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001166";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayCreatePolicyResponseBuilder {
    id: Optional<String>,
    object: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayCreatePolicyResponseBuilder {
    pub fn id(mut self, value: Optional<String>) -> Self {
        self.id = value;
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
    pub fn build(self) -> crate::Result<GatewayCreatePolicyResponse> {
        Ok(GatewayCreatePolicyResponse {
            id: self.id,
            object: self.object,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayCreatePolicyResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayCreatePolicyResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayCreatePolicyResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCreatePolicyResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayCreatePolicyResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCreatePolicyResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001284`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayCreateRateLimitsPolicyRequest {
    #[serde(rename = "name", default)]
    pub name: Optional<String>,
    #[serde(rename = "conditions")]
    pub conditions: Vec<GatewayRequestCondition>,
    #[serde(rename = "group_by")]
    pub group_by: Vec<GatewayRequestGroupBy>,
    #[serde(rename = "type")]
    pub r#type: String,
    #[serde(rename = "unit")]
    pub unit: String,
    #[serde(rename = "value")]
    pub value: FiniteNumber,
    #[serde(rename = "target", default)]
    pub target: Optional<String>,
    #[serde(rename = "workspace_id", default)]
    pub workspace_id: Optional<String>,
    #[serde(rename = "organisation_id", default)]
    pub organisation_id: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayCreateRateLimitsPolicyRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "name",
            "conditions",
            "group_by",
            "type",
            "unit",
            "value",
            "target",
            "workspace_id",
            "organisation_id",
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
        map.serialize_entry("conditions", &self.conditions)?;
        map.serialize_entry("group_by", &self.group_by)?;
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("unit", &self.unit)?;
        map.serialize_entry("value", &self.value)?;
        if !self.target.is_unset() {
            map.serialize_entry("target", &self.target)?;
        }
        if !self.workspace_id.is_unset() {
            map.serialize_entry("workspace_id", &self.workspace_id)?;
        }
        if !self.organisation_id.is_unset() {
            map.serialize_entry("organisation_id", &self.organisation_id)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayCreateRateLimitsPolicyRequest {
    pub fn builder() -> GatewayCreateRateLimitsPolicyRequestBuilder {
        GatewayCreateRateLimitsPolicyRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001284";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayCreateRateLimitsPolicyRequestBuilder {
    name: Optional<String>,
    conditions: Option<Vec<GatewayRequestCondition>>,
    group_by: Option<Vec<GatewayRequestGroupBy>>,
    r#type: Option<String>,
    unit: Option<String>,
    value: Option<FiniteNumber>,
    target: Optional<String>,
    workspace_id: Optional<String>,
    organisation_id: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayCreateRateLimitsPolicyRequestBuilder {
    pub fn name(mut self, value: Optional<String>) -> Self {
        self.name = value;
        self
    }
    pub fn conditions(mut self, value: Vec<GatewayRequestCondition>) -> Self {
        self.conditions = Some(value);
        self
    }
    pub fn group_by(mut self, value: Vec<GatewayRequestGroupBy>) -> Self {
        self.group_by = Some(value);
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
    pub fn target(mut self, value: Optional<String>) -> Self {
        self.target = value;
        self
    }
    pub fn workspace_id(mut self, value: Optional<String>) -> Self {
        self.workspace_id = value;
        self
    }
    pub fn organisation_id(mut self, value: Optional<String>) -> Self {
        self.organisation_id = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayCreateRateLimitsPolicyRequest> {
        Ok(GatewayCreateRateLimitsPolicyRequest {
            name: self.name,
            conditions: self
                .conditions
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            group_by: self
                .group_by
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            unit: self
                .unit
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            value: self
                .value
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            target: self.target,
            workspace_id: self.workspace_id,
            organisation_id: self.organisation_id,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayCreateRateLimitsPolicyRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayCreateRateLimitsPolicyRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayCreateRateLimitsPolicyRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCreateRateLimitsPolicyRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayCreateRateLimitsPolicyRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCreateRateLimitsPolicyRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001616`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayCreateSecretReferenceRequest {
    #[serde(rename = "organisation_id", default)]
    pub organisation_id: Optional<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "slug", default)]
    pub slug: Optional<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "manager_type")]
    pub manager_type: GatewayCreateSecretReferenceRequestManagerType,
    #[serde(rename = "auth_config")]
    pub auth_config: GatewayCreateSecretReferenceRequestAuthConfig,
    #[serde(rename = "secret_path")]
    pub secret_path: String,
    #[serde(rename = "secret_key", default)]
    pub secret_key: Patch<String>,
    #[serde(rename = "allow_all_workspaces", default)]
    pub allow_all_workspaces: Optional<bool>,
    #[serde(rename = "allowed_workspaces", default)]
    pub allowed_workspaces: Optional<Vec<String>>,
    #[serde(rename = "tags", default)]
    pub tags: Patch<GatewayCreateSecretReferenceRequestTags>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayCreateSecretReferenceRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "organisation_id",
            "name",
            "slug",
            "description",
            "manager_type",
            "auth_config",
            "secret_path",
            "secret_key",
            "allow_all_workspaces",
            "allowed_workspaces",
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
        map.serialize_entry("name", &self.name)?;
        if !self.slug.is_unset() {
            map.serialize_entry("slug", &self.slug)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        map.serialize_entry("manager_type", &self.manager_type)?;
        map.serialize_entry("auth_config", &self.auth_config)?;
        map.serialize_entry("secret_path", &self.secret_path)?;
        if !self.secret_key.is_unset() {
            map.serialize_entry("secret_key", &self.secret_key)?;
        }
        if !self.allow_all_workspaces.is_unset() {
            map.serialize_entry("allow_all_workspaces", &self.allow_all_workspaces)?;
        }
        if !self.allowed_workspaces.is_unset() {
            map.serialize_entry("allowed_workspaces", &self.allowed_workspaces)?;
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
impl GatewayCreateSecretReferenceRequest {
    pub fn builder() -> GatewayCreateSecretReferenceRequestBuilder {
        GatewayCreateSecretReferenceRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001616";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayCreateSecretReferenceRequestBuilder {
    organisation_id: Optional<String>,
    name: Option<String>,
    slug: Optional<String>,
    description: Patch<String>,
    manager_type: Option<GatewayCreateSecretReferenceRequestManagerType>,
    auth_config: Option<GatewayCreateSecretReferenceRequestAuthConfig>,
    secret_path: Option<String>,
    secret_key: Patch<String>,
    allow_all_workspaces: Optional<bool>,
    allowed_workspaces: Optional<Vec<String>>,
    tags: Patch<GatewayCreateSecretReferenceRequestTags>,
    extensions: Extensions<JsonValue>,
}
impl GatewayCreateSecretReferenceRequestBuilder {
    pub fn organisation_id(mut self, value: Optional<String>) -> Self {
        self.organisation_id = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn slug(mut self, value: Optional<String>) -> Self {
        self.slug = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn manager_type(mut self, value: GatewayCreateSecretReferenceRequestManagerType) -> Self {
        self.manager_type = Some(value);
        self
    }
    pub fn auth_config(mut self, value: GatewayCreateSecretReferenceRequestAuthConfig) -> Self {
        self.auth_config = Some(value);
        self
    }
    pub fn secret_path(mut self, value: String) -> Self {
        self.secret_path = Some(value);
        self
    }
    pub fn secret_key(mut self, value: Patch<String>) -> Self {
        self.secret_key = value;
        self
    }
    pub fn allow_all_workspaces(mut self, value: Optional<bool>) -> Self {
        self.allow_all_workspaces = value;
        self
    }
    pub fn allowed_workspaces(mut self, value: Optional<Vec<String>>) -> Self {
        self.allowed_workspaces = value;
        self
    }
    pub fn tags(mut self, value: Patch<GatewayCreateSecretReferenceRequestTags>) -> Self {
        self.tags = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayCreateSecretReferenceRequest> {
        Ok(GatewayCreateSecretReferenceRequest {
            organisation_id: self.organisation_id,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            slug: self.slug,
            description: self.description,
            manager_type: self
                .manager_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            auth_config: self
                .auth_config
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            secret_path: self
                .secret_path
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            secret_key: self.secret_key,
            allow_all_workspaces: self.allow_all_workspaces,
            allowed_workspaces: self.allowed_workspaces,
            tags: self.tags,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayCreateSecretReferenceRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayCreateSecretReferenceRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayCreateSecretReferenceRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCreateSecretReferenceRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayCreateSecretReferenceRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCreateSecretReferenceRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001631`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayCreateSecretReferenceRequestAuthConfig {
    Variant1(GatewayRequestAwsAccessKeyAuthConfig),
    Variant2(GatewayRequestAwsAssumedRoleAuthConfig),
    Variant3(GatewayRequestAwsServiceRoleAuthConfig),
    Variant4(GatewayRequestAzureEntraAuthConfig),
    Variant5(GatewayRequestAzureManagedAuthConfig),
    Variant6(GatewayRequestAzureDefaultAuthConfig),
    Variant7(GatewayRequestHashicorpTokenAuthConfig),
    Variant8(GatewayRequestHashicorpAppRoleAuthConfig),
    Variant9(GatewayRequestHashicorpKubernetesAuthConfig),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayCreateSecretReferenceRequestAuthConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCreateSecretReferenceRequestAuthConfig([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001627`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayCreateSecretReferenceRequestManagerType {
    AwsSm,
    AzureKv,
    HashicorpVault,
    Unknown(String),
}
impl GatewayCreateSecretReferenceRequestManagerType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::AwsSm => "aws_sm",
            Self::AzureKv => "azure_kv",
            Self::HashicorpVault => "hashicorp_vault",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayCreateSecretReferenceRequestManagerType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayCreateSecretReferenceRequestManagerType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "aws_sm" => Self::AwsSm,
            "azure_kv" => Self::AzureKv,
            "hashicorp_vault" => Self::HashicorpVault,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayCreateSecretReferenceRequestManagerType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCreateSecretReferenceRequestManagerType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001643`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayCreateSecretReferenceRequestTags {
    #[serde(flatten)]
    pub extensions: Extensions<OpenValue<String>>,
}
impl Serialize for GatewayCreateSecretReferenceRequestTags {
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
impl GatewayCreateSecretReferenceRequestTags {
    pub fn builder() -> GatewayCreateSecretReferenceRequestTagsBuilder {
        GatewayCreateSecretReferenceRequestTagsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001643";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayCreateSecretReferenceRequestTagsBuilder {
    extensions: Extensions<OpenValue<String>>,
}
impl GatewayCreateSecretReferenceRequestTagsBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: OpenValue<String>) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayCreateSecretReferenceRequestTags> {
        Ok(GatewayCreateSecretReferenceRequestTags {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayCreateSecretReferenceRequestTags> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayCreateSecretReferenceRequestTags::parse(value, mode)
    }
}
impl fmt::Debug for GatewayCreateSecretReferenceRequestTagsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCreateSecretReferenceRequestTagsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayCreateSecretReferenceRequestTags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCreateSecretReferenceRequestTags([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001148`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayCreateUsageLimitsPolicyRequest {
    #[serde(rename = "name", default)]
    pub name: Optional<String>,
    #[serde(rename = "conditions")]
    pub conditions: Vec<GatewayRequestCondition>,
    #[serde(rename = "group_by")]
    pub group_by: Vec<GatewayRequestGroupBy>,
    #[serde(rename = "type")]
    pub r#type: String,
    #[serde(rename = "credit_limit")]
    pub credit_limit: FiniteNumber,
    #[serde(rename = "alert_threshold", default)]
    pub alert_threshold: Patch<FiniteNumber>,
    #[serde(rename = "periodic_reset", default)]
    pub periodic_reset: Patch<String>,
    #[serde(rename = "workspace_id", default)]
    pub workspace_id: Optional<String>,
    #[serde(rename = "organisation_id", default)]
    pub organisation_id: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayCreateUsageLimitsPolicyRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "name",
            "conditions",
            "group_by",
            "type",
            "credit_limit",
            "alert_threshold",
            "periodic_reset",
            "workspace_id",
            "organisation_id",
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
        map.serialize_entry("conditions", &self.conditions)?;
        map.serialize_entry("group_by", &self.group_by)?;
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("credit_limit", &self.credit_limit)?;
        if !self.alert_threshold.is_unset() {
            map.serialize_entry("alert_threshold", &self.alert_threshold)?;
        }
        if !self.periodic_reset.is_unset() {
            map.serialize_entry("periodic_reset", &self.periodic_reset)?;
        }
        if !self.workspace_id.is_unset() {
            map.serialize_entry("workspace_id", &self.workspace_id)?;
        }
        if !self.organisation_id.is_unset() {
            map.serialize_entry("organisation_id", &self.organisation_id)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayCreateUsageLimitsPolicyRequest {
    pub fn builder() -> GatewayCreateUsageLimitsPolicyRequestBuilder {
        GatewayCreateUsageLimitsPolicyRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001148";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayCreateUsageLimitsPolicyRequestBuilder {
    name: Optional<String>,
    conditions: Option<Vec<GatewayRequestCondition>>,
    group_by: Option<Vec<GatewayRequestGroupBy>>,
    r#type: Option<String>,
    credit_limit: Option<FiniteNumber>,
    alert_threshold: Patch<FiniteNumber>,
    periodic_reset: Patch<String>,
    workspace_id: Optional<String>,
    organisation_id: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayCreateUsageLimitsPolicyRequestBuilder {
    pub fn name(mut self, value: Optional<String>) -> Self {
        self.name = value;
        self
    }
    pub fn conditions(mut self, value: Vec<GatewayRequestCondition>) -> Self {
        self.conditions = Some(value);
        self
    }
    pub fn group_by(mut self, value: Vec<GatewayRequestGroupBy>) -> Self {
        self.group_by = Some(value);
        self
    }
    pub fn r#type(mut self, value: String) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn credit_limit(mut self, value: FiniteNumber) -> Self {
        self.credit_limit = Some(value);
        self
    }
    pub fn alert_threshold(mut self, value: Patch<FiniteNumber>) -> Self {
        self.alert_threshold = value;
        self
    }
    pub fn periodic_reset(mut self, value: Patch<String>) -> Self {
        self.periodic_reset = value;
        self
    }
    pub fn workspace_id(mut self, value: Optional<String>) -> Self {
        self.workspace_id = value;
        self
    }
    pub fn organisation_id(mut self, value: Optional<String>) -> Self {
        self.organisation_id = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayCreateUsageLimitsPolicyRequest> {
        Ok(GatewayCreateUsageLimitsPolicyRequest {
            name: self.name,
            conditions: self
                .conditions
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            group_by: self
                .group_by
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            credit_limit: self
                .credit_limit
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            alert_threshold: self.alert_threshold,
            periodic_reset: self.periodic_reset,
            workspace_id: self.workspace_id,
            organisation_id: self.organisation_id,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayCreateUsageLimitsPolicyRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayCreateUsageLimitsPolicyRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayCreateUsageLimitsPolicyRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCreateUsageLimitsPolicyRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayCreateUsageLimitsPolicyRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCreateUsageLimitsPolicyRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006625`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayCustomHostConfiguration {
    #[serde(rename = "custom_host", default)]
    pub custom_host: Optional<String>,
    #[serde(rename = "custom_headers", default)]
    pub custom_headers: Optional<TypedMap<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayCustomHostConfiguration {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["custom_host", "custom_headers"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.custom_host.is_unset() {
            map.serialize_entry("custom_host", &self.custom_host)?;
        }
        if !self.custom_headers.is_unset() {
            map.serialize_entry("custom_headers", &self.custom_headers)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayCustomHostConfiguration {
    pub fn builder() -> GatewayCustomHostConfigurationBuilder {
        GatewayCustomHostConfigurationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006625";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayCustomHostConfigurationBuilder {
    custom_host: Optional<String>,
    custom_headers: Optional<TypedMap<String>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayCustomHostConfigurationBuilder {
    pub fn custom_host(mut self, value: Optional<String>) -> Self {
        self.custom_host = value;
        self
    }
    pub fn custom_headers(mut self, value: Optional<TypedMap<String>>) -> Self {
        self.custom_headers = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayCustomHostConfiguration> {
        Ok(GatewayCustomHostConfiguration {
            custom_host: self.custom_host,
            custom_headers: self.custom_headers,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayCustomHostConfiguration> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayCustomHostConfiguration::parse(value, mode)
    }
}
impl fmt::Debug for GatewayCustomHostConfigurationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCustomHostConfigurationBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayCustomHostConfiguration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayCustomHostConfiguration([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006147`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayDefaultsInput {
    #[serde(rename = "metadata", default)]
    pub metadata: Optional<TypedMap<GatewayJsonValue>>,
    #[serde(rename = "config_id", default)]
    pub config_id: Optional<String>,
    #[serde(rename = "allow_config_override", default)]
    pub allow_config_override: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayDefaultsInput {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["metadata", "config_id", "allow_config_override"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.metadata.is_unset() {
            map.serialize_entry("metadata", &self.metadata)?;
        }
        if !self.config_id.is_unset() {
            map.serialize_entry("config_id", &self.config_id)?;
        }
        if !self.allow_config_override.is_unset() {
            map.serialize_entry("allow_config_override", &self.allow_config_override)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayDefaultsInput {
    pub fn builder() -> GatewayDefaultsInputBuilder {
        GatewayDefaultsInputBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006147";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayDefaultsInputBuilder {
    metadata: Optional<TypedMap<GatewayJsonValue>>,
    config_id: Optional<String>,
    allow_config_override: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayDefaultsInputBuilder {
    pub fn metadata(mut self, value: Optional<TypedMap<GatewayJsonValue>>) -> Self {
        self.metadata = value;
        self
    }
    pub fn config_id(mut self, value: Optional<String>) -> Self {
        self.config_id = value;
        self
    }
    pub fn allow_config_override(mut self, value: Optional<bool>) -> Self {
        self.allow_config_override = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayDefaultsInput> {
        Ok(GatewayDefaultsInput {
            metadata: self.metadata,
            config_id: self.config_id,
            allow_config_override: self.allow_config_override,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayDefaultsInput> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayDefaultsInput::parse(value, mode)
    }
}
impl fmt::Debug for GatewayDefaultsInputBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayDefaultsInputBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayDefaultsInput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayDefaultsInput([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007575`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayDeployment {
    #[serde(rename = "connection_status", default)]
    pub connection_status: Optional<String>,
    #[serde(rename = "tags", default)]
    pub tags: Patch<GatewayDeploymentTagsValueValue>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "slug")]
    pub slug: String,
    #[serde(rename = "type")]
    pub r#type: String,
    #[serde(rename = "status")]
    pub status: String,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "last_updated_at")]
    pub last_updated_at: String,
    #[serde(rename = "last_synced_at")]
    pub last_synced_at: Nullable<String>,
    #[serde(rename = "last_resynced_at")]
    pub last_resynced_at: Nullable<String>,
    #[serde(rename = "is_default")]
    pub is_default: FiniteNumber,
    #[serde(rename = "created_by")]
    pub created_by: String,
    #[serde(rename = "object")]
    pub object: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayDeployment {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "connection_status",
            "tags",
            "id",
            "name",
            "slug",
            "type",
            "status",
            "created_at",
            "last_updated_at",
            "last_synced_at",
            "last_resynced_at",
            "is_default",
            "created_by",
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
        if !self.connection_status.is_unset() {
            map.serialize_entry("connection_status", &self.connection_status)?;
        }
        if !self.tags.is_unset() {
            map.serialize_entry("tags", &self.tags)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("slug", &self.slug)?;
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("status", &self.status)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("last_updated_at", &self.last_updated_at)?;
        map.serialize_entry("last_synced_at", &self.last_synced_at)?;
        map.serialize_entry("last_resynced_at", &self.last_resynced_at)?;
        map.serialize_entry("is_default", &self.is_default)?;
        map.serialize_entry("created_by", &self.created_by)?;
        map.serialize_entry("object", &self.object)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayDeployment {
    pub fn builder() -> GatewayDeploymentBuilder {
        GatewayDeploymentBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007575";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayDeploymentBuilder {
    connection_status: Optional<String>,
    tags: Patch<GatewayDeploymentTagsValueValue>,
    id: Option<String>,
    name: Option<String>,
    slug: Option<String>,
    r#type: Option<String>,
    status: Option<String>,
    created_at: Option<String>,
    last_updated_at: Option<String>,
    last_synced_at: Option<Nullable<String>>,
    last_resynced_at: Option<Nullable<String>>,
    is_default: Option<FiniteNumber>,
    created_by: Option<String>,
    object: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayDeploymentBuilder {
    pub fn connection_status(mut self, value: Optional<String>) -> Self {
        self.connection_status = value;
        self
    }
    pub fn tags(mut self, value: Patch<GatewayDeploymentTagsValueValue>) -> Self {
        self.tags = value;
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
    pub fn slug(mut self, value: String) -> Self {
        self.slug = Some(value);
        self
    }
    pub fn r#type(mut self, value: String) -> Self {
        self.r#type = Some(value);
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
    pub fn last_updated_at(mut self, value: String) -> Self {
        self.last_updated_at = Some(value);
        self
    }
    pub fn last_synced_at(mut self, value: Nullable<String>) -> Self {
        self.last_synced_at = Some(value);
        self
    }
    pub fn last_resynced_at(mut self, value: Nullable<String>) -> Self {
        self.last_resynced_at = Some(value);
        self
    }
    pub fn is_default(mut self, value: FiniteNumber) -> Self {
        self.is_default = Some(value);
        self
    }
    pub fn created_by(mut self, value: String) -> Self {
        self.created_by = Some(value);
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
    pub fn build(self) -> crate::Result<GatewayDeployment> {
        Ok(GatewayDeployment {
            connection_status: self.connection_status,
            tags: self.tags,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            slug: self
                .slug
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            last_updated_at: self
                .last_updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            last_synced_at: self
                .last_synced_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            last_resynced_at: self
                .last_resynced_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            is_default: self
                .is_default
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_by: self
                .created_by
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
    ) -> crate::Result<GatewayDeployment> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayDeployment::parse(value, mode)
    }
}
impl fmt::Debug for GatewayDeploymentBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayDeploymentBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayDeployment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayDeployment([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006470`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayDeploymentAuthSettingsInput {
    #[serde(rename = "gateway_base_url", default)]
    pub gateway_base_url: Optional<String>,
    #[serde(rename = "mcp_gateway_base_url", default)]
    pub mcp_gateway_base_url: Optional<String>,
    #[serde(rename = "is_dataservice_hosted", default)]
    pub is_dataservice_hosted: Optional<GatewayDeploymentAuthSettingsInputIsDataserviceHosted>,
    #[serde(rename = "is_playground_proxy_allowed", default)]
    pub is_playground_proxy_allowed:
        Optional<GatewayDeploymentAuthSettingsInputIsPlaygroundProxyAllowed>,
    #[serde(rename = "workspaces_allowed", default)]
    pub workspaces_allowed: Optional<Vec<String>>,
    #[serde(rename = "jwt_subs_allowed", default)]
    pub jwt_subs_allowed: Optional<Vec<String>>,
    #[serde(rename = "jwt_sub_workspace_mapping", default)]
    pub jwt_sub_workspace_mapping: Optional<TypedMap<String>>,
    #[serde(rename = "allow_all_workspaces", default)]
    pub allow_all_workspaces: Optional<bool>,
    #[serde(rename = "remove_workspaces_allowed", default)]
    pub remove_workspaces_allowed: Optional<Vec<String>>,
    #[serde(rename = "remove_subs_allowed", default)]
    pub remove_subs_allowed: Optional<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayDeploymentAuthSettingsInput {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "gateway_base_url",
            "mcp_gateway_base_url",
            "is_dataservice_hosted",
            "is_playground_proxy_allowed",
            "workspaces_allowed",
            "jwt_subs_allowed",
            "jwt_sub_workspace_mapping",
            "allow_all_workspaces",
            "remove_workspaces_allowed",
            "remove_subs_allowed",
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
        if !self.gateway_base_url.is_unset() {
            map.serialize_entry("gateway_base_url", &self.gateway_base_url)?;
        }
        if !self.mcp_gateway_base_url.is_unset() {
            map.serialize_entry("mcp_gateway_base_url", &self.mcp_gateway_base_url)?;
        }
        if !self.is_dataservice_hosted.is_unset() {
            map.serialize_entry("is_dataservice_hosted", &self.is_dataservice_hosted)?;
        }
        if !self.is_playground_proxy_allowed.is_unset() {
            map.serialize_entry(
                "is_playground_proxy_allowed",
                &self.is_playground_proxy_allowed,
            )?;
        }
        if !self.workspaces_allowed.is_unset() {
            map.serialize_entry("workspaces_allowed", &self.workspaces_allowed)?;
        }
        if !self.jwt_subs_allowed.is_unset() {
            map.serialize_entry("jwt_subs_allowed", &self.jwt_subs_allowed)?;
        }
        if !self.jwt_sub_workspace_mapping.is_unset() {
            map.serialize_entry("jwt_sub_workspace_mapping", &self.jwt_sub_workspace_mapping)?;
        }
        if !self.allow_all_workspaces.is_unset() {
            map.serialize_entry("allow_all_workspaces", &self.allow_all_workspaces)?;
        }
        if !self.remove_workspaces_allowed.is_unset() {
            map.serialize_entry("remove_workspaces_allowed", &self.remove_workspaces_allowed)?;
        }
        if !self.remove_subs_allowed.is_unset() {
            map.serialize_entry("remove_subs_allowed", &self.remove_subs_allowed)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayDeploymentAuthSettingsInput {
    pub fn builder() -> GatewayDeploymentAuthSettingsInputBuilder {
        GatewayDeploymentAuthSettingsInputBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006470";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayDeploymentAuthSettingsInputBuilder {
    gateway_base_url: Optional<String>,
    mcp_gateway_base_url: Optional<String>,
    is_dataservice_hosted: Optional<GatewayDeploymentAuthSettingsInputIsDataserviceHosted>,
    is_playground_proxy_allowed:
        Optional<GatewayDeploymentAuthSettingsInputIsPlaygroundProxyAllowed>,
    workspaces_allowed: Optional<Vec<String>>,
    jwt_subs_allowed: Optional<Vec<String>>,
    jwt_sub_workspace_mapping: Optional<TypedMap<String>>,
    allow_all_workspaces: Optional<bool>,
    remove_workspaces_allowed: Optional<Vec<String>>,
    remove_subs_allowed: Optional<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayDeploymentAuthSettingsInputBuilder {
    pub fn gateway_base_url(mut self, value: Optional<String>) -> Self {
        self.gateway_base_url = value;
        self
    }
    pub fn mcp_gateway_base_url(mut self, value: Optional<String>) -> Self {
        self.mcp_gateway_base_url = value;
        self
    }
    pub fn is_dataservice_hosted(
        mut self,
        value: Optional<GatewayDeploymentAuthSettingsInputIsDataserviceHosted>,
    ) -> Self {
        self.is_dataservice_hosted = value;
        self
    }
    pub fn is_playground_proxy_allowed(
        mut self,
        value: Optional<GatewayDeploymentAuthSettingsInputIsPlaygroundProxyAllowed>,
    ) -> Self {
        self.is_playground_proxy_allowed = value;
        self
    }
    pub fn workspaces_allowed(mut self, value: Optional<Vec<String>>) -> Self {
        self.workspaces_allowed = value;
        self
    }
    pub fn jwt_subs_allowed(mut self, value: Optional<Vec<String>>) -> Self {
        self.jwt_subs_allowed = value;
        self
    }
    pub fn jwt_sub_workspace_mapping(mut self, value: Optional<TypedMap<String>>) -> Self {
        self.jwt_sub_workspace_mapping = value;
        self
    }
    pub fn allow_all_workspaces(mut self, value: Optional<bool>) -> Self {
        self.allow_all_workspaces = value;
        self
    }
    pub fn remove_workspaces_allowed(mut self, value: Optional<Vec<String>>) -> Self {
        self.remove_workspaces_allowed = value;
        self
    }
    pub fn remove_subs_allowed(mut self, value: Optional<Vec<String>>) -> Self {
        self.remove_subs_allowed = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayDeploymentAuthSettingsInput> {
        Ok(GatewayDeploymentAuthSettingsInput {
            gateway_base_url: self.gateway_base_url,
            mcp_gateway_base_url: self.mcp_gateway_base_url,
            is_dataservice_hosted: self.is_dataservice_hosted,
            is_playground_proxy_allowed: self.is_playground_proxy_allowed,
            workspaces_allowed: self.workspaces_allowed,
            jwt_subs_allowed: self.jwt_subs_allowed,
            jwt_sub_workspace_mapping: self.jwt_sub_workspace_mapping,
            allow_all_workspaces: self.allow_all_workspaces,
            remove_workspaces_allowed: self.remove_workspaces_allowed,
            remove_subs_allowed: self.remove_subs_allowed,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayDeploymentAuthSettingsInput> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayDeploymentAuthSettingsInput::parse(value, mode)
    }
}
impl fmt::Debug for GatewayDeploymentAuthSettingsInputBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayDeploymentAuthSettingsInputBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayDeploymentAuthSettingsInput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayDeploymentAuthSettingsInput([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006477`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayDeploymentAuthSettingsInputIsDataserviceHosted {
    Variant1(GatewayDeploymentAuthSettingsInputIsDataserviceHostedVariant1),
    Variant2(GatewayDeploymentAuthSettingsInputIsDataserviceHostedVariant2),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayDeploymentAuthSettingsInputIsDataserviceHosted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayDeploymentAuthSettingsInputIsDataserviceHosted([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006478`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize)]
#[serde(transparent)]
pub struct GatewayDeploymentAuthSettingsInputIsDataserviceHostedVariant1(FiniteNumber);
impl GatewayDeploymentAuthSettingsInputIsDataserviceHostedVariant1 {
    pub fn new(value: FiniteNumber) -> crate::Result<Self> {
        if value.as_f64() == Some(0.0) {
            Ok(Self(value))
        } else {
            Err(crate::Error::new(crate::ErrorKind::Validation))
        }
    }
    pub fn as_inner(&self) -> &FiniteNumber {
        &self.0
    }
    pub fn into_inner(self) -> FiniteNumber {
        self.0
    }
}
impl<'de> Deserialize<'de> for GatewayDeploymentAuthSettingsInputIsDataserviceHostedVariant1 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = FiniteNumber::deserialize(d)?;
        Self::new(value).map_err(|_| serde::de::Error::custom("literal value mismatch"))
    }
}
impl fmt::Debug for GatewayDeploymentAuthSettingsInputIsDataserviceHostedVariant1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayDeploymentAuthSettingsInputIsDataserviceHostedVariant1([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006479`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize)]
#[serde(transparent)]
pub struct GatewayDeploymentAuthSettingsInputIsDataserviceHostedVariant2(FiniteNumber);
impl GatewayDeploymentAuthSettingsInputIsDataserviceHostedVariant2 {
    pub fn new(value: FiniteNumber) -> crate::Result<Self> {
        if value.as_f64() == Some(1.0) {
            Ok(Self(value))
        } else {
            Err(crate::Error::new(crate::ErrorKind::Validation))
        }
    }
    pub fn as_inner(&self) -> &FiniteNumber {
        &self.0
    }
    pub fn into_inner(self) -> FiniteNumber {
        self.0
    }
}
impl<'de> Deserialize<'de> for GatewayDeploymentAuthSettingsInputIsDataserviceHostedVariant2 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = FiniteNumber::deserialize(d)?;
        Self::new(value).map_err(|_| serde::de::Error::custom("literal value mismatch"))
    }
}
impl fmt::Debug for GatewayDeploymentAuthSettingsInputIsDataserviceHostedVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayDeploymentAuthSettingsInputIsDataserviceHostedVariant2([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006481`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayDeploymentAuthSettingsInputIsPlaygroundProxyAllowed {
    Variant1(GatewayDeploymentAuthSettingsInputIsPlaygroundProxyAllowedVariant1),
    Variant2(GatewayDeploymentAuthSettingsInputIsPlaygroundProxyAllowedVariant2),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayDeploymentAuthSettingsInputIsPlaygroundProxyAllowed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayDeploymentAuthSettingsInputIsPlaygroundProxyAllowed([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006482`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize)]
#[serde(transparent)]
pub struct GatewayDeploymentAuthSettingsInputIsPlaygroundProxyAllowedVariant1(FiniteNumber);
impl GatewayDeploymentAuthSettingsInputIsPlaygroundProxyAllowedVariant1 {
    pub fn new(value: FiniteNumber) -> crate::Result<Self> {
        if value.as_f64() == Some(0.0) {
            Ok(Self(value))
        } else {
            Err(crate::Error::new(crate::ErrorKind::Validation))
        }
    }
    pub fn as_inner(&self) -> &FiniteNumber {
        &self.0
    }
    pub fn into_inner(self) -> FiniteNumber {
        self.0
    }
}
impl<'de> Deserialize<'de> for GatewayDeploymentAuthSettingsInputIsPlaygroundProxyAllowedVariant1 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = FiniteNumber::deserialize(d)?;
        Self::new(value).map_err(|_| serde::de::Error::custom("literal value mismatch"))
    }
}
impl fmt::Debug for GatewayDeploymentAuthSettingsInputIsPlaygroundProxyAllowedVariant1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayDeploymentAuthSettingsInputIsPlaygroundProxyAllowedVariant1([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s006483`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize)]
#[serde(transparent)]
pub struct GatewayDeploymentAuthSettingsInputIsPlaygroundProxyAllowedVariant2(FiniteNumber);
impl GatewayDeploymentAuthSettingsInputIsPlaygroundProxyAllowedVariant2 {
    pub fn new(value: FiniteNumber) -> crate::Result<Self> {
        if value.as_f64() == Some(1.0) {
            Ok(Self(value))
        } else {
            Err(crate::Error::new(crate::ErrorKind::Validation))
        }
    }
    pub fn as_inner(&self) -> &FiniteNumber {
        &self.0
    }
    pub fn into_inner(self) -> FiniteNumber {
        self.0
    }
}
impl<'de> Deserialize<'de> for GatewayDeploymentAuthSettingsInputIsPlaygroundProxyAllowedVariant2 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = FiniteNumber::deserialize(d)?;
        Self::new(value).map_err(|_| serde::de::Error::custom("literal value mismatch"))
    }
}
impl fmt::Debug for GatewayDeploymentAuthSettingsInputIsPlaygroundProxyAllowedVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayDeploymentAuthSettingsInputIsPlaygroundProxyAllowedVariant2([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s006497`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayDeploymentCreateRequest {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "type")]
    pub r#type: GatewayDeploymentType,
    #[serde(rename = "organisation_id")]
    pub organisation_id: String,
    #[serde(rename = "auth_settings", default)]
    pub auth_settings: Optional<GatewayDeploymentAuthSettingsInput>,
    #[serde(rename = "deployment_config", default)]
    pub deployment_config: Optional<GatewayJsonObject>,
    #[serde(rename = "is_default", default)]
    pub is_default: Optional<bool>,
    #[serde(rename = "slug", default)]
    pub slug: Optional<String>,
    #[serde(rename = "tags", default)]
    pub tags: Patch<GatewayDeploymentCreateRequestTags>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayDeploymentCreateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "name",
            "type",
            "organisation_id",
            "auth_settings",
            "deployment_config",
            "is_default",
            "slug",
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
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("organisation_id", &self.organisation_id)?;
        if !self.auth_settings.is_unset() {
            map.serialize_entry("auth_settings", &self.auth_settings)?;
        }
        if !self.deployment_config.is_unset() {
            map.serialize_entry("deployment_config", &self.deployment_config)?;
        }
        if !self.is_default.is_unset() {
            map.serialize_entry("is_default", &self.is_default)?;
        }
        if !self.slug.is_unset() {
            map.serialize_entry("slug", &self.slug)?;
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
impl GatewayDeploymentCreateRequest {
    pub fn builder() -> GatewayDeploymentCreateRequestBuilder {
        GatewayDeploymentCreateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006497";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayDeploymentCreateRequestBuilder {
    name: Option<String>,
    r#type: Option<GatewayDeploymentType>,
    organisation_id: Option<String>,
    auth_settings: Optional<GatewayDeploymentAuthSettingsInput>,
    deployment_config: Optional<GatewayJsonObject>,
    is_default: Optional<bool>,
    slug: Optional<String>,
    tags: Patch<GatewayDeploymentCreateRequestTags>,
    extensions: Extensions<JsonValue>,
}
impl GatewayDeploymentCreateRequestBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn r#type(mut self, value: GatewayDeploymentType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn organisation_id(mut self, value: String) -> Self {
        self.organisation_id = Some(value);
        self
    }
    pub fn auth_settings(mut self, value: Optional<GatewayDeploymentAuthSettingsInput>) -> Self {
        self.auth_settings = value;
        self
    }
    pub fn deployment_config(mut self, value: Optional<GatewayJsonObject>) -> Self {
        self.deployment_config = value;
        self
    }
    pub fn is_default(mut self, value: Optional<bool>) -> Self {
        self.is_default = value;
        self
    }
    pub fn slug(mut self, value: Optional<String>) -> Self {
        self.slug = value;
        self
    }
    pub fn tags(mut self, value: Patch<GatewayDeploymentCreateRequestTags>) -> Self {
        self.tags = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayDeploymentCreateRequest> {
        Ok(GatewayDeploymentCreateRequest {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            organisation_id: self
                .organisation_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            auth_settings: self.auth_settings,
            deployment_config: self.deployment_config,
            is_default: self.is_default,
            slug: self.slug,
            tags: self.tags,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayDeploymentCreateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayDeploymentCreateRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayDeploymentCreateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayDeploymentCreateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayDeploymentCreateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayDeploymentCreateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006507`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayDeploymentCreateRequestTags(
    Intersection<GatewayDeploymentTags, GatewayJsonObject>,
);
impl GatewayDeploymentCreateRequestTags {
    pub fn new(left: GatewayDeploymentTags, right: GatewayJsonObject) -> crate::Result<Self> {
        Intersection::new(left, right).map(Self)
    }
    pub fn left(&self) -> &GatewayDeploymentTags {
        self.0.left()
    }
    pub fn right(&self) -> &GatewayJsonObject {
        self.0.right()
    }
}
impl fmt::Debug for GatewayDeploymentCreateRequestTags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayDeploymentCreateRequestTags([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007639`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayDeploymentCreateResponse {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "client_auth")]
    pub client_auth: String,
    #[serde(rename = "credentials")]
    pub credentials: GatewayDeploymentCreateResponseCredentials,
    #[serde(rename = "organisation_id")]
    pub organisation_id: String,
    #[serde(rename = "object")]
    pub object: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayDeploymentCreateResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "client_auth",
            "credentials",
            "organisation_id",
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
        map.serialize_entry("client_auth", &self.client_auth)?;
        map.serialize_entry("credentials", &self.credentials)?;
        map.serialize_entry("organisation_id", &self.organisation_id)?;
        map.serialize_entry("object", &self.object)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayDeploymentCreateResponse {
    pub fn builder() -> GatewayDeploymentCreateResponseBuilder {
        GatewayDeploymentCreateResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007639";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayDeploymentCreateResponseBuilder {
    id: Option<String>,
    client_auth: Option<String>,
    credentials: Option<GatewayDeploymentCreateResponseCredentials>,
    organisation_id: Option<String>,
    object: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayDeploymentCreateResponseBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn client_auth(mut self, value: String) -> Self {
        self.client_auth = Some(value);
        self
    }
    pub fn credentials(mut self, value: GatewayDeploymentCreateResponseCredentials) -> Self {
        self.credentials = Some(value);
        self
    }
    pub fn organisation_id(mut self, value: String) -> Self {
        self.organisation_id = Some(value);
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
    pub fn build(self) -> crate::Result<GatewayDeploymentCreateResponse> {
        Ok(GatewayDeploymentCreateResponse {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            client_auth: self
                .client_auth
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            credentials: self
                .credentials
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            organisation_id: self
                .organisation_id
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
    ) -> crate::Result<GatewayDeploymentCreateResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayDeploymentCreateResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayDeploymentCreateResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayDeploymentCreateResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayDeploymentCreateResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayDeploymentCreateResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007643`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayDeploymentCreateResponseCredentials {
    #[serde(rename = "username")]
    pub username: String,
    #[serde(rename = "password")]
    pub password: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayDeploymentCreateResponseCredentials {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["username", "password"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("username", &self.username)?;
        map.serialize_entry("password", &self.password)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayDeploymentCreateResponseCredentials {
    pub fn builder() -> GatewayDeploymentCreateResponseCredentialsBuilder {
        GatewayDeploymentCreateResponseCredentialsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007643";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayDeploymentCreateResponseCredentialsBuilder {
    username: Option<String>,
    password: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayDeploymentCreateResponseCredentialsBuilder {
    pub fn username(mut self, value: String) -> Self {
        self.username = Some(value);
        self
    }
    pub fn password(mut self, value: String) -> Self {
        self.password = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayDeploymentCreateResponseCredentials> {
        Ok(GatewayDeploymentCreateResponseCredentials {
            username: self
                .username
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            password: self
                .password
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayDeploymentCreateResponseCredentials> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayDeploymentCreateResponseCredentials::parse(value, mode)
    }
}
impl fmt::Debug for GatewayDeploymentCreateResponseCredentialsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayDeploymentCreateResponseCredentialsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayDeploymentCreateResponseCredentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayDeploymentCreateResponseCredentials([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007595`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayDeploymentDetail {
    #[serde(rename = "connection_status", default)]
    pub connection_status: Optional<String>,
    #[serde(rename = "tags", default)]
    pub tags: Patch<GatewayDeploymentTagsValueValue>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "slug")]
    pub slug: String,
    #[serde(rename = "type")]
    pub r#type: String,
    #[serde(rename = "status")]
    pub status: String,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "last_updated_at")]
    pub last_updated_at: String,
    #[serde(rename = "last_synced_at")]
    pub last_synced_at: Nullable<String>,
    #[serde(rename = "last_resynced_at")]
    pub last_resynced_at: Nullable<String>,
    #[serde(rename = "is_default")]
    pub is_default: FiniteNumber,
    #[serde(rename = "created_by")]
    pub created_by: String,
    #[serde(rename = "object")]
    pub object: String,
    #[serde(rename = "credentials", default)]
    pub credentials: Optional<GatewayDeploymentDetailCredentials>,
    #[serde(rename = "deployment_config")]
    pub deployment_config: Nullable<TypedMap<JsonValue>>,
    #[serde(rename = "auth_settings", default)]
    pub auth_settings: Optional<GatewayDeploymentDetailAuthSettings>,
    #[serde(rename = "client_auth", default)]
    pub client_auth: Optional<String>,
    #[serde(rename = "workspaces", default)]
    pub workspaces: Optional<Vec<GatewayDeploymentDetailWorkspacesItem>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayDeploymentDetail {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "connection_status",
            "tags",
            "id",
            "name",
            "slug",
            "type",
            "status",
            "created_at",
            "last_updated_at",
            "last_synced_at",
            "last_resynced_at",
            "is_default",
            "created_by",
            "object",
            "credentials",
            "deployment_config",
            "auth_settings",
            "client_auth",
            "workspaces",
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
        if !self.connection_status.is_unset() {
            map.serialize_entry("connection_status", &self.connection_status)?;
        }
        if !self.tags.is_unset() {
            map.serialize_entry("tags", &self.tags)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("slug", &self.slug)?;
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("status", &self.status)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("last_updated_at", &self.last_updated_at)?;
        map.serialize_entry("last_synced_at", &self.last_synced_at)?;
        map.serialize_entry("last_resynced_at", &self.last_resynced_at)?;
        map.serialize_entry("is_default", &self.is_default)?;
        map.serialize_entry("created_by", &self.created_by)?;
        map.serialize_entry("object", &self.object)?;
        if !self.credentials.is_unset() {
            map.serialize_entry("credentials", &self.credentials)?;
        }
        map.serialize_entry("deployment_config", &self.deployment_config)?;
        if !self.auth_settings.is_unset() {
            map.serialize_entry("auth_settings", &self.auth_settings)?;
        }
        if !self.client_auth.is_unset() {
            map.serialize_entry("client_auth", &self.client_auth)?;
        }
        if !self.workspaces.is_unset() {
            map.serialize_entry("workspaces", &self.workspaces)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayDeploymentDetail {
    pub fn builder() -> GatewayDeploymentDetailBuilder {
        GatewayDeploymentDetailBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007595";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayDeploymentDetailBuilder {
    connection_status: Optional<String>,
    tags: Patch<GatewayDeploymentTagsValueValue>,
    id: Option<String>,
    name: Option<String>,
    slug: Option<String>,
    r#type: Option<String>,
    status: Option<String>,
    created_at: Option<String>,
    last_updated_at: Option<String>,
    last_synced_at: Option<Nullable<String>>,
    last_resynced_at: Option<Nullable<String>>,
    is_default: Option<FiniteNumber>,
    created_by: Option<String>,
    object: Option<String>,
    credentials: Optional<GatewayDeploymentDetailCredentials>,
    deployment_config: Option<Nullable<TypedMap<JsonValue>>>,
    auth_settings: Optional<GatewayDeploymentDetailAuthSettings>,
    client_auth: Optional<String>,
    workspaces: Optional<Vec<GatewayDeploymentDetailWorkspacesItem>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayDeploymentDetailBuilder {
    pub fn connection_status(mut self, value: Optional<String>) -> Self {
        self.connection_status = value;
        self
    }
    pub fn tags(mut self, value: Patch<GatewayDeploymentTagsValueValue>) -> Self {
        self.tags = value;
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
    pub fn slug(mut self, value: String) -> Self {
        self.slug = Some(value);
        self
    }
    pub fn r#type(mut self, value: String) -> Self {
        self.r#type = Some(value);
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
    pub fn last_updated_at(mut self, value: String) -> Self {
        self.last_updated_at = Some(value);
        self
    }
    pub fn last_synced_at(mut self, value: Nullable<String>) -> Self {
        self.last_synced_at = Some(value);
        self
    }
    pub fn last_resynced_at(mut self, value: Nullable<String>) -> Self {
        self.last_resynced_at = Some(value);
        self
    }
    pub fn is_default(mut self, value: FiniteNumber) -> Self {
        self.is_default = Some(value);
        self
    }
    pub fn created_by(mut self, value: String) -> Self {
        self.created_by = Some(value);
        self
    }
    pub fn object(mut self, value: String) -> Self {
        self.object = Some(value);
        self
    }
    pub fn credentials(mut self, value: Optional<GatewayDeploymentDetailCredentials>) -> Self {
        self.credentials = value;
        self
    }
    pub fn deployment_config(mut self, value: Nullable<TypedMap<JsonValue>>) -> Self {
        self.deployment_config = Some(value);
        self
    }
    pub fn auth_settings(mut self, value: Optional<GatewayDeploymentDetailAuthSettings>) -> Self {
        self.auth_settings = value;
        self
    }
    pub fn client_auth(mut self, value: Optional<String>) -> Self {
        self.client_auth = value;
        self
    }
    pub fn workspaces(
        mut self,
        value: Optional<Vec<GatewayDeploymentDetailWorkspacesItem>>,
    ) -> Self {
        self.workspaces = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayDeploymentDetail> {
        Ok(GatewayDeploymentDetail {
            connection_status: self.connection_status,
            tags: self.tags,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            slug: self
                .slug
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            last_updated_at: self
                .last_updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            last_synced_at: self
                .last_synced_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            last_resynced_at: self
                .last_resynced_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            is_default: self
                .is_default
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_by: self
                .created_by
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            credentials: self.credentials,
            deployment_config: self
                .deployment_config
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            auth_settings: self.auth_settings,
            client_auth: self.client_auth,
            workspaces: self.workspaces,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayDeploymentDetail> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayDeploymentDetail::parse(value, mode)
    }
}
impl fmt::Debug for GatewayDeploymentDetailBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayDeploymentDetailBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayDeploymentDetail {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayDeploymentDetail([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007606`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayDeploymentDetailAuthSettings {
    #[serde(rename = "gateway_base_url", default)]
    pub gateway_base_url: Optional<String>,
    #[serde(rename = "mcp_gateway_base_url", default)]
    pub mcp_gateway_base_url: Optional<String>,
    #[serde(rename = "private_link_endpoint", default)]
    pub private_link_endpoint: Optional<String>,
    #[serde(rename = "use_private_link_proxy", default)]
    pub use_private_link_proxy: Optional<FiniteNumber>,
    #[serde(rename = "is_dataservice_hosted", default)]
    pub is_dataservice_hosted: Optional<FiniteNumber>,
    #[serde(rename = "is_playground_proxy_allowed", default)]
    pub is_playground_proxy_allowed: Optional<FiniteNumber>,
    #[serde(rename = "jwt_subs_allowed", default)]
    pub jwt_subs_allowed: Optional<Vec<String>>,
    #[serde(rename = "jwt_sub_workspace_mapping", default)]
    pub jwt_sub_workspace_mapping: Optional<TypedMap<String>>,
    #[serde(rename = "disable_portkey_gateway")]
    pub disable_portkey_gateway: FiniteNumber,
    #[serde(rename = "workspaces_allowed")]
    pub workspaces_allowed: Vec<String>,
    #[serde(rename = "allow_all_workspaces")]
    pub allow_all_workspaces: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayDeploymentDetailAuthSettings {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "gateway_base_url",
            "mcp_gateway_base_url",
            "private_link_endpoint",
            "use_private_link_proxy",
            "is_dataservice_hosted",
            "is_playground_proxy_allowed",
            "jwt_subs_allowed",
            "jwt_sub_workspace_mapping",
            "disable_portkey_gateway",
            "workspaces_allowed",
            "allow_all_workspaces",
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
        if !self.gateway_base_url.is_unset() {
            map.serialize_entry("gateway_base_url", &self.gateway_base_url)?;
        }
        if !self.mcp_gateway_base_url.is_unset() {
            map.serialize_entry("mcp_gateway_base_url", &self.mcp_gateway_base_url)?;
        }
        if !self.private_link_endpoint.is_unset() {
            map.serialize_entry("private_link_endpoint", &self.private_link_endpoint)?;
        }
        if !self.use_private_link_proxy.is_unset() {
            map.serialize_entry("use_private_link_proxy", &self.use_private_link_proxy)?;
        }
        if !self.is_dataservice_hosted.is_unset() {
            map.serialize_entry("is_dataservice_hosted", &self.is_dataservice_hosted)?;
        }
        if !self.is_playground_proxy_allowed.is_unset() {
            map.serialize_entry(
                "is_playground_proxy_allowed",
                &self.is_playground_proxy_allowed,
            )?;
        }
        if !self.jwt_subs_allowed.is_unset() {
            map.serialize_entry("jwt_subs_allowed", &self.jwt_subs_allowed)?;
        }
        if !self.jwt_sub_workspace_mapping.is_unset() {
            map.serialize_entry("jwt_sub_workspace_mapping", &self.jwt_sub_workspace_mapping)?;
        }
        map.serialize_entry("disable_portkey_gateway", &self.disable_portkey_gateway)?;
        map.serialize_entry("workspaces_allowed", &self.workspaces_allowed)?;
        map.serialize_entry("allow_all_workspaces", &self.allow_all_workspaces)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayDeploymentDetailAuthSettings {
    pub fn builder() -> GatewayDeploymentDetailAuthSettingsBuilder {
        GatewayDeploymentDetailAuthSettingsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007606";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayDeploymentDetailAuthSettingsBuilder {
    gateway_base_url: Optional<String>,
    mcp_gateway_base_url: Optional<String>,
    private_link_endpoint: Optional<String>,
    use_private_link_proxy: Optional<FiniteNumber>,
    is_dataservice_hosted: Optional<FiniteNumber>,
    is_playground_proxy_allowed: Optional<FiniteNumber>,
    jwt_subs_allowed: Optional<Vec<String>>,
    jwt_sub_workspace_mapping: Optional<TypedMap<String>>,
    disable_portkey_gateway: Option<FiniteNumber>,
    workspaces_allowed: Option<Vec<String>>,
    allow_all_workspaces: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayDeploymentDetailAuthSettingsBuilder {
    pub fn gateway_base_url(mut self, value: Optional<String>) -> Self {
        self.gateway_base_url = value;
        self
    }
    pub fn mcp_gateway_base_url(mut self, value: Optional<String>) -> Self {
        self.mcp_gateway_base_url = value;
        self
    }
    pub fn private_link_endpoint(mut self, value: Optional<String>) -> Self {
        self.private_link_endpoint = value;
        self
    }
    pub fn use_private_link_proxy(mut self, value: Optional<FiniteNumber>) -> Self {
        self.use_private_link_proxy = value;
        self
    }
    pub fn is_dataservice_hosted(mut self, value: Optional<FiniteNumber>) -> Self {
        self.is_dataservice_hosted = value;
        self
    }
    pub fn is_playground_proxy_allowed(mut self, value: Optional<FiniteNumber>) -> Self {
        self.is_playground_proxy_allowed = value;
        self
    }
    pub fn jwt_subs_allowed(mut self, value: Optional<Vec<String>>) -> Self {
        self.jwt_subs_allowed = value;
        self
    }
    pub fn jwt_sub_workspace_mapping(mut self, value: Optional<TypedMap<String>>) -> Self {
        self.jwt_sub_workspace_mapping = value;
        self
    }
    pub fn disable_portkey_gateway(mut self, value: FiniteNumber) -> Self {
        self.disable_portkey_gateway = Some(value);
        self
    }
    pub fn workspaces_allowed(mut self, value: Vec<String>) -> Self {
        self.workspaces_allowed = Some(value);
        self
    }
    pub fn allow_all_workspaces(mut self, value: FiniteNumber) -> Self {
        self.allow_all_workspaces = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayDeploymentDetailAuthSettings> {
        Ok(GatewayDeploymentDetailAuthSettings {
            gateway_base_url: self.gateway_base_url,
            mcp_gateway_base_url: self.mcp_gateway_base_url,
            private_link_endpoint: self.private_link_endpoint,
            use_private_link_proxy: self.use_private_link_proxy,
            is_dataservice_hosted: self.is_dataservice_hosted,
            is_playground_proxy_allowed: self.is_playground_proxy_allowed,
            jwt_subs_allowed: self.jwt_subs_allowed,
            jwt_sub_workspace_mapping: self.jwt_sub_workspace_mapping,
            disable_portkey_gateway: self
                .disable_portkey_gateway
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            workspaces_allowed: self
                .workspaces_allowed
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            allow_all_workspaces: self
                .allow_all_workspaces
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayDeploymentDetailAuthSettings> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayDeploymentDetailAuthSettings::parse(value, mode)
    }
}
impl fmt::Debug for GatewayDeploymentDetailAuthSettingsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayDeploymentDetailAuthSettingsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayDeploymentDetailAuthSettings {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayDeploymentDetailAuthSettings([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007597`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayDeploymentDetailCredentials {
    #[serde(rename = "username")]
    pub username: String,
    #[serde(rename = "password")]
    pub password: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayDeploymentDetailCredentials {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["username", "password"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("username", &self.username)?;
        map.serialize_entry("password", &self.password)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayDeploymentDetailCredentials {
    pub fn builder() -> GatewayDeploymentDetailCredentialsBuilder {
        GatewayDeploymentDetailCredentialsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007597";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayDeploymentDetailCredentialsBuilder {
    username: Option<String>,
    password: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayDeploymentDetailCredentialsBuilder {
    pub fn username(mut self, value: String) -> Self {
        self.username = Some(value);
        self
    }
    pub fn password(mut self, value: String) -> Self {
        self.password = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayDeploymentDetailCredentials> {
        Ok(GatewayDeploymentDetailCredentials {
            username: self
                .username
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            password: self
                .password
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayDeploymentDetailCredentials> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayDeploymentDetailCredentials::parse(value, mode)
    }
}
impl fmt::Debug for GatewayDeploymentDetailCredentialsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayDeploymentDetailCredentialsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayDeploymentDetailCredentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayDeploymentDetailCredentials([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007635`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayDeploymentDetailWorkspacesItem {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "slug")]
    pub slug: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayDeploymentDetailWorkspacesItem {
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
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("slug", &self.slug)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayDeploymentDetailWorkspacesItem {
    pub fn builder() -> GatewayDeploymentDetailWorkspacesItemBuilder {
        GatewayDeploymentDetailWorkspacesItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007635";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayDeploymentDetailWorkspacesItemBuilder {
    id: Option<String>,
    slug: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayDeploymentDetailWorkspacesItemBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn slug(mut self, value: String) -> Self {
        self.slug = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayDeploymentDetailWorkspacesItem> {
        Ok(GatewayDeploymentDetailWorkspacesItem {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            slug: self
                .slug
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayDeploymentDetailWorkspacesItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayDeploymentDetailWorkspacesItem::parse(value, mode)
    }
}
impl fmt::Debug for GatewayDeploymentDetailWorkspacesItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayDeploymentDetailWorkspacesItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayDeploymentDetailWorkspacesItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayDeploymentDetailWorkspacesItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007649`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayDeploymentPingResponse {
    #[serde(rename = "status")]
    pub status: String,
    #[serde(rename = "gateway_base_url")]
    pub gateway_base_url: String,
    #[serde(rename = "outbound")]
    pub outbound: GatewayDeploymentPingResponseOutbound,
    #[serde(rename = "inbound")]
    pub inbound: GatewayDeploymentPingResponseInbound,
    #[serde(rename = "object")]
    pub object: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayDeploymentPingResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "status",
            "gateway_base_url",
            "outbound",
            "inbound",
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
        map.serialize_entry("status", &self.status)?;
        map.serialize_entry("gateway_base_url", &self.gateway_base_url)?;
        map.serialize_entry("outbound", &self.outbound)?;
        map.serialize_entry("inbound", &self.inbound)?;
        map.serialize_entry("object", &self.object)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayDeploymentPingResponse {
    pub fn builder() -> GatewayDeploymentPingResponseBuilder {
        GatewayDeploymentPingResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007649";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayDeploymentPingResponseBuilder {
    status: Option<String>,
    gateway_base_url: Option<String>,
    outbound: Option<GatewayDeploymentPingResponseOutbound>,
    inbound: Option<GatewayDeploymentPingResponseInbound>,
    object: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayDeploymentPingResponseBuilder {
    pub fn status(mut self, value: String) -> Self {
        self.status = Some(value);
        self
    }
    pub fn gateway_base_url(mut self, value: String) -> Self {
        self.gateway_base_url = Some(value);
        self
    }
    pub fn outbound(mut self, value: GatewayDeploymentPingResponseOutbound) -> Self {
        self.outbound = Some(value);
        self
    }
    pub fn inbound(mut self, value: GatewayDeploymentPingResponseInbound) -> Self {
        self.inbound = Some(value);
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
    pub fn build(self) -> crate::Result<GatewayDeploymentPingResponse> {
        Ok(GatewayDeploymentPingResponse {
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            gateway_base_url: self
                .gateway_base_url
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            outbound: self
                .outbound
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            inbound: self
                .inbound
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
    ) -> crate::Result<GatewayDeploymentPingResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayDeploymentPingResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayDeploymentPingResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayDeploymentPingResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayDeploymentPingResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayDeploymentPingResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007662`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayDeploymentPingResponseInbound {
    #[serde(rename = "status")]
    pub status: String,
    #[serde(rename = "error", default)]
    pub error: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayDeploymentPingResponseInbound {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["status", "error"];
        if self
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayDeploymentPingResponseInbound {
    pub fn builder() -> GatewayDeploymentPingResponseInboundBuilder {
        GatewayDeploymentPingResponseInboundBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007662";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayDeploymentPingResponseInboundBuilder {
    status: Option<String>,
    error: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayDeploymentPingResponseInboundBuilder {
    pub fn status(mut self, value: String) -> Self {
        self.status = Some(value);
        self
    }
    pub fn error(mut self, value: Optional<String>) -> Self {
        self.error = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayDeploymentPingResponseInbound> {
        Ok(GatewayDeploymentPingResponseInbound {
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            error: self.error,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayDeploymentPingResponseInbound> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayDeploymentPingResponseInbound::parse(value, mode)
    }
}
impl fmt::Debug for GatewayDeploymentPingResponseInboundBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayDeploymentPingResponseInboundBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayDeploymentPingResponseInbound {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayDeploymentPingResponseInbound([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007653`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayDeploymentPingResponseOutbound {
    #[serde(rename = "status")]
    pub status: String,
    #[serde(rename = "status_code", default)]
    pub status_code: Optional<FiniteNumber>,
    #[serde(rename = "version", default)]
    pub version: Optional<String>,
    #[serde(rename = "error", default)]
    pub error: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayDeploymentPingResponseOutbound {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["status", "status_code", "version", "error"];
        if self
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
        if !self.status_code.is_unset() {
            map.serialize_entry("status_code", &self.status_code)?;
        }
        if !self.version.is_unset() {
            map.serialize_entry("version", &self.version)?;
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
impl GatewayDeploymentPingResponseOutbound {
    pub fn builder() -> GatewayDeploymentPingResponseOutboundBuilder {
        GatewayDeploymentPingResponseOutboundBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007653";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayDeploymentPingResponseOutboundBuilder {
    status: Option<String>,
    status_code: Optional<FiniteNumber>,
    version: Optional<String>,
    error: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayDeploymentPingResponseOutboundBuilder {
    pub fn status(mut self, value: String) -> Self {
        self.status = Some(value);
        self
    }
    pub fn status_code(mut self, value: Optional<FiniteNumber>) -> Self {
        self.status_code = value;
        self
    }
    pub fn version(mut self, value: Optional<String>) -> Self {
        self.version = value;
        self
    }
    pub fn error(mut self, value: Optional<String>) -> Self {
        self.error = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayDeploymentPingResponseOutbound> {
        Ok(GatewayDeploymentPingResponseOutbound {
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status_code: self.status_code,
            version: self.version,
            error: self.error,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayDeploymentPingResponseOutbound> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayDeploymentPingResponseOutbound::parse(value, mode)
    }
}
impl fmt::Debug for GatewayDeploymentPingResponseOutboundBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayDeploymentPingResponseOutboundBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayDeploymentPingResponseOutbound {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayDeploymentPingResponseOutbound([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006514`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayDeploymentStatus {
    Active,
    Archived,
    Unknown(String),
}
impl GatewayDeploymentStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Active => "active",
            Self::Archived => "archived",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayDeploymentStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayDeploymentStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "active" => Self::Active,
            "archived" => Self::Archived,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayDeploymentStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayDeploymentStatus([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001991`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayDeploymentTags(Nullable<GatewayDeploymentTagsValueValue>);
impl GatewayDeploymentTags {
    pub fn new(value: Nullable<GatewayDeploymentTagsValueValue>) -> Self {
        Self(value)
    }
    pub fn as_inner(&self) -> &Nullable<GatewayDeploymentTagsValueValue> {
        &self.0
    }
    pub fn into_inner(self) -> Nullable<GatewayDeploymentTagsValueValue> {
        self.0
    }
}
impl fmt::Debug for GatewayDeploymentTags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayDeploymentTags([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001992`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayDeploymentTagsValueValue {
    #[serde(flatten)]
    pub extensions: Extensions<OpenValue<String>>,
}
impl Serialize for GatewayDeploymentTagsValueValue {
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
impl GatewayDeploymentTagsValueValue {
    pub fn builder() -> GatewayDeploymentTagsValueValueBuilder {
        GatewayDeploymentTagsValueValueBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001992";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayDeploymentTagsValueValueBuilder {
    extensions: Extensions<OpenValue<String>>,
}
impl GatewayDeploymentTagsValueValueBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: OpenValue<String>) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayDeploymentTagsValueValue> {
        Ok(GatewayDeploymentTagsValueValue {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayDeploymentTagsValueValue> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayDeploymentTagsValueValue::parse(value, mode)
    }
}
impl fmt::Debug for GatewayDeploymentTagsValueValueBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayDeploymentTagsValueValueBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayDeploymentTagsValueValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayDeploymentTagsValueValue([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006499`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayDeploymentType {
    NonProduction,
    Production,
    Unknown(String),
}
impl GatewayDeploymentType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::NonProduction => "non_production",
            Self::Production => "production",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayDeploymentType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayDeploymentType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "non_production" => Self::NonProduction,
            "production" => Self::Production,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayDeploymentType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayDeploymentType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006508`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayDeploymentUpdateRequest {
    #[serde(rename = "name", default)]
    pub name: Optional<String>,
    #[serde(rename = "type", default)]
    pub r#type: Optional<GatewayDeploymentType>,
    #[serde(rename = "status", default)]
    pub status: Optional<GatewayDeploymentStatus>,
    #[serde(rename = "deployment_config", default)]
    pub deployment_config: Patch<GatewayJsonObject>,
    #[serde(rename = "is_default", default)]
    pub is_default: Optional<bool>,
    #[serde(rename = "rotate_auth", default)]
    pub rotate_auth: Optional<bool>,
    #[serde(rename = "override_existing", default)]
    pub override_existing: Optional<bool>,
    #[serde(rename = "auth_settings", default)]
    pub auth_settings: Optional<GatewayDeploymentAuthSettingsInput>,
    #[serde(rename = "tags", default)]
    pub tags: Patch<GatewayDeploymentUpdateRequestTags>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayDeploymentUpdateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "name",
            "type",
            "status",
            "deployment_config",
            "is_default",
            "rotate_auth",
            "override_existing",
            "auth_settings",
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
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        if !self.deployment_config.is_unset() {
            map.serialize_entry("deployment_config", &self.deployment_config)?;
        }
        if !self.is_default.is_unset() {
            map.serialize_entry("is_default", &self.is_default)?;
        }
        if !self.rotate_auth.is_unset() {
            map.serialize_entry("rotate_auth", &self.rotate_auth)?;
        }
        if !self.override_existing.is_unset() {
            map.serialize_entry("override_existing", &self.override_existing)?;
        }
        if !self.auth_settings.is_unset() {
            map.serialize_entry("auth_settings", &self.auth_settings)?;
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
impl GatewayDeploymentUpdateRequest {
    pub fn builder() -> GatewayDeploymentUpdateRequestBuilder {
        GatewayDeploymentUpdateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006508";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayDeploymentUpdateRequestBuilder {
    name: Optional<String>,
    r#type: Optional<GatewayDeploymentType>,
    status: Optional<GatewayDeploymentStatus>,
    deployment_config: Patch<GatewayJsonObject>,
    is_default: Optional<bool>,
    rotate_auth: Optional<bool>,
    override_existing: Optional<bool>,
    auth_settings: Optional<GatewayDeploymentAuthSettingsInput>,
    tags: Patch<GatewayDeploymentUpdateRequestTags>,
    extensions: Extensions<JsonValue>,
}
impl GatewayDeploymentUpdateRequestBuilder {
    pub fn name(mut self, value: Optional<String>) -> Self {
        self.name = value;
        self
    }
    pub fn r#type(mut self, value: Optional<GatewayDeploymentType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn status(mut self, value: Optional<GatewayDeploymentStatus>) -> Self {
        self.status = value;
        self
    }
    pub fn deployment_config(mut self, value: Patch<GatewayJsonObject>) -> Self {
        self.deployment_config = value;
        self
    }
    pub fn is_default(mut self, value: Optional<bool>) -> Self {
        self.is_default = value;
        self
    }
    pub fn rotate_auth(mut self, value: Optional<bool>) -> Self {
        self.rotate_auth = value;
        self
    }
    pub fn override_existing(mut self, value: Optional<bool>) -> Self {
        self.override_existing = value;
        self
    }
    pub fn auth_settings(mut self, value: Optional<GatewayDeploymentAuthSettingsInput>) -> Self {
        self.auth_settings = value;
        self
    }
    pub fn tags(mut self, value: Patch<GatewayDeploymentUpdateRequestTags>) -> Self {
        self.tags = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayDeploymentUpdateRequest> {
        Ok(GatewayDeploymentUpdateRequest {
            name: self.name,
            r#type: self.r#type,
            status: self.status,
            deployment_config: self.deployment_config,
            is_default: self.is_default,
            rotate_auth: self.rotate_auth,
            override_existing: self.override_existing,
            auth_settings: self.auth_settings,
            tags: self.tags,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayDeploymentUpdateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayDeploymentUpdateRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayDeploymentUpdateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayDeploymentUpdateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayDeploymentUpdateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayDeploymentUpdateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006526`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayDeploymentUpdateRequestTags(
    Intersection<GatewayDeploymentTags, GatewayJsonObject>,
);
impl GatewayDeploymentUpdateRequestTags {
    pub fn new(left: GatewayDeploymentTags, right: GatewayJsonObject) -> crate::Result<Self> {
        Intersection::new(left, right).map(Self)
    }
    pub fn left(&self) -> &GatewayDeploymentTags {
        self.0.left()
    }
    pub fn right(&self) -> &GatewayJsonObject {
        self.0.right()
    }
}
impl fmt::Debug for GatewayDeploymentUpdateRequestTags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayDeploymentUpdateRequestTags([REDACTED])")
    }
}

/// Native typed contract for frozen schema `ts_t002774`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayDottedValueEntry {
    #[serde(rename = "path")]
    pub path: String,
    #[serde(rename = "value")]
    pub value: Nullable<GatewayJsonValue>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayDottedValueEntry {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["path", "value"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("path", &self.path)?;
        map.serialize_entry("value", &self.value)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayDottedValueEntry {
    pub fn builder() -> GatewayDottedValueEntryBuilder {
        GatewayDottedValueEntryBuilder::default()
    }
}
#[derive(Default)]
pub struct GatewayDottedValueEntryBuilder {
    path: Option<String>,
    value: Option<Nullable<GatewayJsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayDottedValueEntryBuilder {
    pub fn path(mut self, value: String) -> Self {
        self.path = Some(value);
        self
    }
    pub fn value(mut self, value: Nullable<GatewayJsonValue>) -> Self {
        self.value = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayDottedValueEntry> {
        Ok(GatewayDottedValueEntry {
            path: self
                .path
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            value: self
                .value
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for GatewayDottedValueEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayDottedValueEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayDottedValueEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayDottedValueEntry([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001514`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayDownloadLogsResponse {
    #[serde(rename = "signed_url")]
    pub signed_url: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayDownloadLogsResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["signed_url"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("signed_url", &self.signed_url)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayDownloadLogsResponse {
    pub fn builder() -> GatewayDownloadLogsResponseBuilder {
        GatewayDownloadLogsResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001514";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayDownloadLogsResponseBuilder {
    signed_url: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayDownloadLogsResponseBuilder {
    pub fn signed_url(mut self, value: String) -> Self {
        self.signed_url = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayDownloadLogsResponse> {
        Ok(GatewayDownloadLogsResponse {
            signed_url: self
                .signed_url
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayDownloadLogsResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayDownloadLogsResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayDownloadLogsResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayDownloadLogsResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayDownloadLogsResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayDownloadLogsResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000308`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayEndsWithParameters {
    #[serde(rename = "suffix")]
    pub suffix: String,
    #[serde(rename = "not", default)]
    pub not: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayEndsWithParameters {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["suffix", "not"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("suffix", &self.suffix)?;
        if !self.not.is_unset() {
            map.serialize_entry("not", &self.not)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayEndsWithParameters {
    pub fn builder() -> GatewayEndsWithParametersBuilder {
        GatewayEndsWithParametersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000308";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayEndsWithParametersBuilder {
    suffix: Option<String>,
    not: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayEndsWithParametersBuilder {
    pub fn suffix(mut self, value: String) -> Self {
        self.suffix = Some(value);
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
    pub fn build(self) -> crate::Result<GatewayEndsWithParameters> {
        Ok(GatewayEndsWithParameters {
            suffix: self
                .suffix
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            not: self.not,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayEndsWithParameters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayEndsWithParameters::parse(value, mode)
    }
}
impl fmt::Debug for GatewayEndsWithParametersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayEndsWithParametersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayEndsWithParameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayEndsWithParameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001380`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayExportItem {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "organisation_id")]
    pub organisation_id: String,
    #[serde(rename = "filters")]
    pub filters: GatewayGenerationsFilterSchema,
    #[serde(rename = "requested_data")]
    pub requested_data: GatewayLogExportsRequestedData,
    #[serde(rename = "status")]
    pub status: String,
    #[serde(rename = "description")]
    pub description: String,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "last_updated_at")]
    pub last_updated_at: String,
    #[serde(rename = "created_by")]
    pub created_by: String,
    #[serde(rename = "workspace_id")]
    pub workspace_id: String,
    #[serde(rename = "object")]
    pub object: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayExportItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "organisation_id",
            "filters",
            "requested_data",
            "status",
            "description",
            "created_at",
            "last_updated_at",
            "created_by",
            "workspace_id",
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
        map.serialize_entry("organisation_id", &self.organisation_id)?;
        map.serialize_entry("filters", &self.filters)?;
        map.serialize_entry("requested_data", &self.requested_data)?;
        map.serialize_entry("status", &self.status)?;
        map.serialize_entry("description", &self.description)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("last_updated_at", &self.last_updated_at)?;
        map.serialize_entry("created_by", &self.created_by)?;
        map.serialize_entry("workspace_id", &self.workspace_id)?;
        map.serialize_entry("object", &self.object)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayExportItem {
    pub fn builder() -> GatewayExportItemBuilder {
        GatewayExportItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001380";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayExportItemBuilder {
    id: Option<String>,
    organisation_id: Option<String>,
    filters: Option<GatewayGenerationsFilterSchema>,
    requested_data: Option<GatewayLogExportsRequestedData>,
    status: Option<String>,
    description: Option<String>,
    created_at: Option<String>,
    last_updated_at: Option<String>,
    created_by: Option<String>,
    workspace_id: Option<String>,
    object: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayExportItemBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn organisation_id(mut self, value: String) -> Self {
        self.organisation_id = Some(value);
        self
    }
    pub fn filters(mut self, value: GatewayGenerationsFilterSchema) -> Self {
        self.filters = Some(value);
        self
    }
    pub fn requested_data(mut self, value: GatewayLogExportsRequestedData) -> Self {
        self.requested_data = Some(value);
        self
    }
    pub fn status(mut self, value: String) -> Self {
        self.status = Some(value);
        self
    }
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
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
    pub fn created_by(mut self, value: String) -> Self {
        self.created_by = Some(value);
        self
    }
    pub fn workspace_id(mut self, value: String) -> Self {
        self.workspace_id = Some(value);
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
    pub fn build(self) -> crate::Result<GatewayExportItem> {
        Ok(GatewayExportItem {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            organisation_id: self
                .organisation_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            filters: self
                .filters
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            requested_data: self
                .requested_data
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            last_updated_at: self
                .last_updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_by: self
                .created_by
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            workspace_id: self
                .workspace_id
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
    ) -> crate::Result<GatewayExportItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayExportItem::parse(value, mode)
    }
}
impl fmt::Debug for GatewayExportItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayExportItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayExportItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayExportItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001391`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayExportListResponse {
    #[serde(rename = "object", default)]
    pub object: Optional<String>,
    #[serde(rename = "total", default)]
    pub total: Optional<FiniteNumber>,
    #[serde(rename = "data", default)]
    pub data: Optional<Vec<GatewayExportItem>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayExportListResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["object", "total", "data"];
        if self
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
        if !self.total.is_unset() {
            map.serialize_entry("total", &self.total)?;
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
impl GatewayExportListResponse {
    pub fn builder() -> GatewayExportListResponseBuilder {
        GatewayExportListResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001391";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayExportListResponseBuilder {
    object: Optional<String>,
    total: Optional<FiniteNumber>,
    data: Optional<Vec<GatewayExportItem>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayExportListResponseBuilder {
    pub fn object(mut self, value: Optional<String>) -> Self {
        self.object = value;
        self
    }
    pub fn total(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total = value;
        self
    }
    pub fn data(mut self, value: Optional<Vec<GatewayExportItem>>) -> Self {
        self.data = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayExportListResponse> {
        Ok(GatewayExportListResponse {
            object: self.object,
            total: self.total,
            data: self.data,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayExportListResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayExportListResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayExportListResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayExportListResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayExportListResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayExportListResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001510`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayExportTaskResponse {
    #[serde(rename = "message")]
    pub message: String,
    #[serde(rename = "object")]
    pub object: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayExportTaskResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["message", "object"];
        if self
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
        map.serialize_entry("object", &self.object)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayExportTaskResponse {
    pub fn builder() -> GatewayExportTaskResponseBuilder {
        GatewayExportTaskResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001510";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayExportTaskResponseBuilder {
    message: Option<String>,
    object: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayExportTaskResponseBuilder {
    pub fn message(mut self, value: String) -> Self {
        self.message = Some(value);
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
    pub fn build(self) -> crate::Result<GatewayExportTaskResponse> {
        Ok(GatewayExportTaskResponse {
            message: self
                .message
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
    ) -> crate::Result<GatewayExportTaskResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayExportTaskResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayExportTaskResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayExportTaskResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayExportTaskResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayExportTaskResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000604`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayFilterBoundariesResponse {
    #[serde(rename = "success")]
    pub success: bool,
    #[serde(rename = "data")]
    pub data: GatewayFilterBoundariesResponseData,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayFilterBoundariesResponse {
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
impl GatewayFilterBoundariesResponse {
    pub fn builder() -> GatewayFilterBoundariesResponseBuilder {
        GatewayFilterBoundariesResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000604";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayFilterBoundariesResponseBuilder {
    success: Option<bool>,
    data: Option<GatewayFilterBoundariesResponseData>,
    extensions: Extensions<JsonValue>,
}
impl GatewayFilterBoundariesResponseBuilder {
    pub fn success(mut self, value: bool) -> Self {
        self.success = Some(value);
        self
    }
    pub fn data(mut self, value: GatewayFilterBoundariesResponseData) -> Self {
        self.data = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayFilterBoundariesResponse> {
        Ok(GatewayFilterBoundariesResponse {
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
    ) -> crate::Result<GatewayFilterBoundariesResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayFilterBoundariesResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayFilterBoundariesResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayFilterBoundariesResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayFilterBoundariesResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayFilterBoundariesResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000607`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayFilterBoundariesResponseData {
    #[serde(rename = "total_units_max")]
    pub total_units_max: Nullable<FiniteNumber>,
    #[serde(rename = "total_units_min")]
    pub total_units_min: Nullable<FiniteNumber>,
    #[serde(rename = "cost_max")]
    pub cost_max: Nullable<FiniteNumber>,
    #[serde(rename = "cost_min")]
    pub cost_min: Nullable<FiniteNumber>,
    #[serde(rename = "unique_ai_models")]
    pub unique_ai_models: Vec<GatewayFilterBoundariesResponseDataUniqueAiModelsItem>,
    #[serde(rename = "unique_status_codes")]
    pub unique_status_codes: Vec<FiniteNumber>,
    #[serde(rename = "unique_environments")]
    pub unique_environments: Vec<String>,
    #[serde(rename = "unique_prompt_ids")]
    pub unique_prompt_ids: Vec<String>,
    #[serde(rename = "unique_virtual_keys")]
    pub unique_virtual_keys: Vec<String>,
    #[serde(rename = "unique_configs")]
    pub unique_configs: Vec<String>,
    #[serde(rename = "unique_api_keys")]
    pub unique_api_keys: Vec<String>,
    #[serde(rename = "unique_metadata_keys")]
    pub unique_metadata_keys: Vec<String>,
    #[serde(rename = "isQuotaExceeded")]
    pub is_quota_exceeded: bool,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayFilterBoundariesResponseData {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "total_units_max",
            "total_units_min",
            "cost_max",
            "cost_min",
            "unique_ai_models",
            "unique_status_codes",
            "unique_environments",
            "unique_prompt_ids",
            "unique_virtual_keys",
            "unique_configs",
            "unique_api_keys",
            "unique_metadata_keys",
            "isQuotaExceeded",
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
        map.serialize_entry("total_units_max", &self.total_units_max)?;
        map.serialize_entry("total_units_min", &self.total_units_min)?;
        map.serialize_entry("cost_max", &self.cost_max)?;
        map.serialize_entry("cost_min", &self.cost_min)?;
        map.serialize_entry("unique_ai_models", &self.unique_ai_models)?;
        map.serialize_entry("unique_status_codes", &self.unique_status_codes)?;
        map.serialize_entry("unique_environments", &self.unique_environments)?;
        map.serialize_entry("unique_prompt_ids", &self.unique_prompt_ids)?;
        map.serialize_entry("unique_virtual_keys", &self.unique_virtual_keys)?;
        map.serialize_entry("unique_configs", &self.unique_configs)?;
        map.serialize_entry("unique_api_keys", &self.unique_api_keys)?;
        map.serialize_entry("unique_metadata_keys", &self.unique_metadata_keys)?;
        map.serialize_entry("isQuotaExceeded", &self.is_quota_exceeded)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayFilterBoundariesResponseData {
    pub fn builder() -> GatewayFilterBoundariesResponseDataBuilder {
        GatewayFilterBoundariesResponseDataBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000607";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayFilterBoundariesResponseDataBuilder {
    total_units_max: Option<Nullable<FiniteNumber>>,
    total_units_min: Option<Nullable<FiniteNumber>>,
    cost_max: Option<Nullable<FiniteNumber>>,
    cost_min: Option<Nullable<FiniteNumber>>,
    unique_ai_models: Option<Vec<GatewayFilterBoundariesResponseDataUniqueAiModelsItem>>,
    unique_status_codes: Option<Vec<FiniteNumber>>,
    unique_environments: Option<Vec<String>>,
    unique_prompt_ids: Option<Vec<String>>,
    unique_virtual_keys: Option<Vec<String>>,
    unique_configs: Option<Vec<String>>,
    unique_api_keys: Option<Vec<String>>,
    unique_metadata_keys: Option<Vec<String>>,
    is_quota_exceeded: Option<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayFilterBoundariesResponseDataBuilder {
    pub fn total_units_max(mut self, value: Nullable<FiniteNumber>) -> Self {
        self.total_units_max = Some(value);
        self
    }
    pub fn total_units_min(mut self, value: Nullable<FiniteNumber>) -> Self {
        self.total_units_min = Some(value);
        self
    }
    pub fn cost_max(mut self, value: Nullable<FiniteNumber>) -> Self {
        self.cost_max = Some(value);
        self
    }
    pub fn cost_min(mut self, value: Nullable<FiniteNumber>) -> Self {
        self.cost_min = Some(value);
        self
    }
    pub fn unique_ai_models(
        mut self,
        value: Vec<GatewayFilterBoundariesResponseDataUniqueAiModelsItem>,
    ) -> Self {
        self.unique_ai_models = Some(value);
        self
    }
    pub fn unique_status_codes(mut self, value: Vec<FiniteNumber>) -> Self {
        self.unique_status_codes = Some(value);
        self
    }
    pub fn unique_environments(mut self, value: Vec<String>) -> Self {
        self.unique_environments = Some(value);
        self
    }
    pub fn unique_prompt_ids(mut self, value: Vec<String>) -> Self {
        self.unique_prompt_ids = Some(value);
        self
    }
    pub fn unique_virtual_keys(mut self, value: Vec<String>) -> Self {
        self.unique_virtual_keys = Some(value);
        self
    }
    pub fn unique_configs(mut self, value: Vec<String>) -> Self {
        self.unique_configs = Some(value);
        self
    }
    pub fn unique_api_keys(mut self, value: Vec<String>) -> Self {
        self.unique_api_keys = Some(value);
        self
    }
    pub fn unique_metadata_keys(mut self, value: Vec<String>) -> Self {
        self.unique_metadata_keys = Some(value);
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
    pub fn build(self) -> crate::Result<GatewayFilterBoundariesResponseData> {
        Ok(GatewayFilterBoundariesResponseData {
            total_units_max: self
                .total_units_max
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total_units_min: self
                .total_units_min
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            cost_max: self
                .cost_max
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            cost_min: self
                .cost_min
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            unique_ai_models: self
                .unique_ai_models
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            unique_status_codes: self
                .unique_status_codes
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            unique_environments: self
                .unique_environments
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            unique_prompt_ids: self
                .unique_prompt_ids
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            unique_virtual_keys: self
                .unique_virtual_keys
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            unique_configs: self
                .unique_configs
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            unique_api_keys: self
                .unique_api_keys
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            unique_metadata_keys: self
                .unique_metadata_keys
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
    ) -> crate::Result<GatewayFilterBoundariesResponseData> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayFilterBoundariesResponseData::parse(value, mode)
    }
}
impl fmt::Debug for GatewayFilterBoundariesResponseDataBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayFilterBoundariesResponseDataBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayFilterBoundariesResponseData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayFilterBoundariesResponseData([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000618`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayFilterBoundariesResponseDataUniqueAiModelsItem {
    #[serde(rename = "ai_model")]
    pub ai_model: String,
    #[serde(rename = "ai_organisation")]
    pub ai_organisation: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayFilterBoundariesResponseDataUniqueAiModelsItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["ai_model", "ai_organisation"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("ai_model", &self.ai_model)?;
        map.serialize_entry("ai_organisation", &self.ai_organisation)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayFilterBoundariesResponseDataUniqueAiModelsItem {
    pub fn builder() -> GatewayFilterBoundariesResponseDataUniqueAiModelsItemBuilder {
        GatewayFilterBoundariesResponseDataUniqueAiModelsItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000618";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayFilterBoundariesResponseDataUniqueAiModelsItemBuilder {
    ai_model: Option<String>,
    ai_organisation: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayFilterBoundariesResponseDataUniqueAiModelsItemBuilder {
    pub fn ai_model(mut self, value: String) -> Self {
        self.ai_model = Some(value);
        self
    }
    pub fn ai_organisation(mut self, value: String) -> Self {
        self.ai_organisation = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayFilterBoundariesResponseDataUniqueAiModelsItem> {
        Ok(GatewayFilterBoundariesResponseDataUniqueAiModelsItem {
            ai_model: self
                .ai_model
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            ai_organisation: self
                .ai_organisation
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayFilterBoundariesResponseDataUniqueAiModelsItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayFilterBoundariesResponseDataUniqueAiModelsItem::parse(value, mode)
    }
}
impl fmt::Debug for GatewayFilterBoundariesResponseDataUniqueAiModelsItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayFilterBoundariesResponseDataUniqueAiModelsItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayFilterBoundariesResponseDataUniqueAiModelsItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayFilterBoundariesResponseDataUniqueAiModelsItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001326`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayGenerationsFilterSchema {
    #[serde(rename = "time_of_generation_min", default)]
    pub time_of_generation_min: Optional<String>,
    #[serde(rename = "time_of_generation_max", default)]
    pub time_of_generation_max: Optional<String>,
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
    pub metadata: Optional<GatewayGenerationsFilterSchemaMetadata>,
    #[serde(rename = "ai_org_model", default)]
    pub ai_org_model: Optional<String>,
    #[serde(rename = "weighted_feedback_min", default)]
    pub weighted_feedback_min: Optional<FiniteNumber>,
    #[serde(rename = "weighted_feedback_max", default)]
    pub weighted_feedback_max: Optional<FiniteNumber>,
    #[serde(rename = "virtual_keys", default)]
    pub virtual_keys: Optional<String>,
    #[serde(rename = "trace_id", default)]
    pub trace_id: Optional<GatewayGenerationsFilterSchemaTraceId>,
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
impl Serialize for GatewayGenerationsFilterSchema {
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
        if !self.time_of_generation_min.is_unset() {
            map.serialize_entry("time_of_generation_min", &self.time_of_generation_min)?;
        }
        if !self.time_of_generation_max.is_unset() {
            map.serialize_entry("time_of_generation_max", &self.time_of_generation_max)?;
        }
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
impl GatewayGenerationsFilterSchema {
    pub fn builder() -> GatewayGenerationsFilterSchemaBuilder {
        GatewayGenerationsFilterSchemaBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001326";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayGenerationsFilterSchemaBuilder {
    time_of_generation_min: Optional<String>,
    time_of_generation_max: Optional<String>,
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
    metadata: Optional<GatewayGenerationsFilterSchemaMetadata>,
    ai_org_model: Optional<String>,
    weighted_feedback_min: Optional<FiniteNumber>,
    weighted_feedback_max: Optional<FiniteNumber>,
    virtual_keys: Optional<String>,
    trace_id: Optional<GatewayGenerationsFilterSchemaTraceId>,
    configs: Optional<String>,
    workspace_slug: Optional<String>,
    prompt_slug: Optional<String>,
    page_size: Optional<FiniteNumber>,
    current_page: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayGenerationsFilterSchemaBuilder {
    pub fn time_of_generation_min(mut self, value: Optional<String>) -> Self {
        self.time_of_generation_min = value;
        self
    }
    pub fn time_of_generation_max(mut self, value: Optional<String>) -> Self {
        self.time_of_generation_max = value;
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
    pub fn metadata(mut self, value: Optional<GatewayGenerationsFilterSchemaMetadata>) -> Self {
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
    pub fn trace_id(mut self, value: Optional<GatewayGenerationsFilterSchemaTraceId>) -> Self {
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
    pub fn build(self) -> crate::Result<GatewayGenerationsFilterSchema> {
        Ok(GatewayGenerationsFilterSchema {
            time_of_generation_min: self.time_of_generation_min,
            time_of_generation_max: self.time_of_generation_max,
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
    ) -> crate::Result<GatewayGenerationsFilterSchema> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayGenerationsFilterSchema::parse(value, mode)
    }
}
impl fmt::Debug for GatewayGenerationsFilterSchemaBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGenerationsFilterSchemaBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayGenerationsFilterSchema {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGenerationsFilterSchema([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001353`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayGenerationsFilterSchemaMetadata {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayGenerationsFilterSchemaMetadata {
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
impl GatewayGenerationsFilterSchemaMetadata {
    pub fn builder() -> GatewayGenerationsFilterSchemaMetadataBuilder {
        GatewayGenerationsFilterSchemaMetadataBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001353";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayGenerationsFilterSchemaMetadataBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayGenerationsFilterSchemaMetadataBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayGenerationsFilterSchemaMetadata> {
        Ok(GatewayGenerationsFilterSchemaMetadata {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayGenerationsFilterSchemaMetadata> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayGenerationsFilterSchemaMetadata::parse(value, mode)
    }
}
impl fmt::Debug for GatewayGenerationsFilterSchemaMetadataBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGenerationsFilterSchemaMetadataBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayGenerationsFilterSchemaMetadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGenerationsFilterSchemaMetadata([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001364`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayGenerationsFilterSchemaTraceId {
    Variant1(String),
    Variant2(Vec<String>),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayGenerationsFilterSchemaTraceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGenerationsFilterSchemaTraceId([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007308`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayGlobalWorkspaceAccess {
    #[serde(rename = "enabled")]
    pub enabled: bool,
    #[serde(rename = "rate_limits", default)]
    pub rate_limits: Patch<GatewayGlobalWorkspaceAccessRateLimits>,
    #[serde(rename = "usage_limits", default)]
    pub usage_limits: Patch<GatewayGlobalWorkspaceAccessUsageLimits>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayGlobalWorkspaceAccess {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["enabled", "rate_limits", "usage_limits"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("enabled", &self.enabled)?;
        if !self.rate_limits.is_unset() {
            map.serialize_entry("rate_limits", &self.rate_limits)?;
        }
        if !self.usage_limits.is_unset() {
            map.serialize_entry("usage_limits", &self.usage_limits)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayGlobalWorkspaceAccess {
    pub fn builder() -> GatewayGlobalWorkspaceAccessBuilder {
        GatewayGlobalWorkspaceAccessBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007308";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayGlobalWorkspaceAccessBuilder {
    enabled: Option<bool>,
    rate_limits: Patch<GatewayGlobalWorkspaceAccessRateLimits>,
    usage_limits: Patch<GatewayGlobalWorkspaceAccessUsageLimits>,
    extensions: Extensions<JsonValue>,
}
impl GatewayGlobalWorkspaceAccessBuilder {
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }
    pub fn rate_limits(mut self, value: Patch<GatewayGlobalWorkspaceAccessRateLimits>) -> Self {
        self.rate_limits = value;
        self
    }
    pub fn usage_limits(mut self, value: Patch<GatewayGlobalWorkspaceAccessUsageLimits>) -> Self {
        self.usage_limits = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayGlobalWorkspaceAccess> {
        Ok(GatewayGlobalWorkspaceAccess {
            enabled: self
                .enabled
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rate_limits: self.rate_limits,
            usage_limits: self.usage_limits,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayGlobalWorkspaceAccess> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayGlobalWorkspaceAccess::parse(value, mode)
    }
}
impl fmt::Debug for GatewayGlobalWorkspaceAccessBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGlobalWorkspaceAccessBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayGlobalWorkspaceAccess {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGlobalWorkspaceAccess([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006161`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayGlobalWorkspaceAccessInput {
    #[serde(rename = "enabled")]
    pub enabled: bool,
    #[serde(rename = "usage_limits", default)]
    pub usage_limits: Patch<Vec<GatewayUsageLimitInput>>,
    #[serde(rename = "rate_limits", default)]
    pub rate_limits: Patch<Vec<GatewayRateLimitInput>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayGlobalWorkspaceAccessInput {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["enabled", "usage_limits", "rate_limits"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("enabled", &self.enabled)?;
        if !self.usage_limits.is_unset() {
            map.serialize_entry("usage_limits", &self.usage_limits)?;
        }
        if !self.rate_limits.is_unset() {
            map.serialize_entry("rate_limits", &self.rate_limits)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayGlobalWorkspaceAccessInput {
    pub fn builder() -> GatewayGlobalWorkspaceAccessInputBuilder {
        GatewayGlobalWorkspaceAccessInputBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006161";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayGlobalWorkspaceAccessInputBuilder {
    enabled: Option<bool>,
    usage_limits: Patch<Vec<GatewayUsageLimitInput>>,
    rate_limits: Patch<Vec<GatewayRateLimitInput>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayGlobalWorkspaceAccessInputBuilder {
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }
    pub fn usage_limits(mut self, value: Patch<Vec<GatewayUsageLimitInput>>) -> Self {
        self.usage_limits = value;
        self
    }
    pub fn rate_limits(mut self, value: Patch<Vec<GatewayRateLimitInput>>) -> Self {
        self.rate_limits = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayGlobalWorkspaceAccessInput> {
        Ok(GatewayGlobalWorkspaceAccessInput {
            enabled: self
                .enabled
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            usage_limits: self.usage_limits,
            rate_limits: self.rate_limits,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayGlobalWorkspaceAccessInput> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayGlobalWorkspaceAccessInput::parse(value, mode)
    }
}
impl fmt::Debug for GatewayGlobalWorkspaceAccessInputBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGlobalWorkspaceAccessInputBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayGlobalWorkspaceAccessInput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGlobalWorkspaceAccessInput([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007313`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayGlobalWorkspaceAccessRateLimits {
    Variant1(Vec<GatewayRateLimit>),
    Variant2(TypedMap<JsonValue>),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayGlobalWorkspaceAccessRateLimits {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGlobalWorkspaceAccessRateLimits([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007320`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayGlobalWorkspaceAccessUsageLimits {
    Variant1(Vec<GatewayUsageLimit>),
    Variant2(TypedMap<JsonValue>),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayGlobalWorkspaceAccessUsageLimits {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGlobalWorkspaceAccessUsageLimits([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001077`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayGroupBy {
    #[serde(rename = "key")]
    pub key: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayGroupBy {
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
impl GatewayGroupBy {
    pub fn builder() -> GatewayGroupByBuilder {
        GatewayGroupByBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001077";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayGroupByBuilder {
    key: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayGroupByBuilder {
    pub fn key(mut self, value: String) -> Self {
        self.key = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayGroupBy> {
        Ok(GatewayGroupBy {
            key: self
                .key
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<GatewayGroupBy> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayGroupBy::parse(value, mode)
    }
}
impl fmt::Debug for GatewayGroupByBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGroupByBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayGroupBy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGroupBy([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006864`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayGroupRow {
    #[serde(rename = "requests")]
    pub requests: FiniteNumber,
    #[serde(rename = "cost", default)]
    pub cost: Optional<FiniteNumber>,
    #[serde(rename = "avg_latency", default)]
    pub avg_latency: Optional<FiniteNumber>,
    #[serde(rename = "avg_tokens", default)]
    pub avg_tokens: Optional<FiniteNumber>,
    #[serde(rename = "total_tokens", default)]
    pub total_tokens: Optional<FiniteNumber>,
    #[serde(rename = "success_rate", default)]
    pub success_rate: Optional<FiniteNumber>,
    #[serde(rename = "last_seen", default)]
    pub last_seen: Optional<String>,
    #[serde(rename = "object")]
    pub object: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayGroupRow {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "requests",
            "cost",
            "avg_latency",
            "avg_tokens",
            "total_tokens",
            "success_rate",
            "last_seen",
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
        map.serialize_entry("requests", &self.requests)?;
        if !self.cost.is_unset() {
            map.serialize_entry("cost", &self.cost)?;
        }
        if !self.avg_latency.is_unset() {
            map.serialize_entry("avg_latency", &self.avg_latency)?;
        }
        if !self.avg_tokens.is_unset() {
            map.serialize_entry("avg_tokens", &self.avg_tokens)?;
        }
        if !self.total_tokens.is_unset() {
            map.serialize_entry("total_tokens", &self.total_tokens)?;
        }
        if !self.success_rate.is_unset() {
            map.serialize_entry("success_rate", &self.success_rate)?;
        }
        if !self.last_seen.is_unset() {
            map.serialize_entry("last_seen", &self.last_seen)?;
        }
        map.serialize_entry("object", &self.object)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayGroupRow {
    pub fn builder() -> GatewayGroupRowBuilder {
        GatewayGroupRowBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006864";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayGroupRowBuilder {
    requests: Option<FiniteNumber>,
    cost: Optional<FiniteNumber>,
    avg_latency: Optional<FiniteNumber>,
    avg_tokens: Optional<FiniteNumber>,
    total_tokens: Optional<FiniteNumber>,
    success_rate: Optional<FiniteNumber>,
    last_seen: Optional<String>,
    object: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayGroupRowBuilder {
    pub fn requests(mut self, value: FiniteNumber) -> Self {
        self.requests = Some(value);
        self
    }
    pub fn cost(mut self, value: Optional<FiniteNumber>) -> Self {
        self.cost = value;
        self
    }
    pub fn avg_latency(mut self, value: Optional<FiniteNumber>) -> Self {
        self.avg_latency = value;
        self
    }
    pub fn avg_tokens(mut self, value: Optional<FiniteNumber>) -> Self {
        self.avg_tokens = value;
        self
    }
    pub fn total_tokens(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total_tokens = value;
        self
    }
    pub fn success_rate(mut self, value: Optional<FiniteNumber>) -> Self {
        self.success_rate = value;
        self
    }
    pub fn last_seen(mut self, value: Optional<String>) -> Self {
        self.last_seen = value;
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
    pub fn build(self) -> crate::Result<GatewayGroupRow> {
        Ok(GatewayGroupRow {
            requests: self
                .requests
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            cost: self.cost,
            avg_latency: self.avg_latency,
            avg_tokens: self.avg_tokens,
            total_tokens: self.total_tokens,
            success_rate: self.success_rate,
            last_seen: self.last_seen,
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<GatewayGroupRow> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayGroupRow::parse(value, mode)
    }
}
impl fmt::Debug for GatewayGroupRowBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGroupRowBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayGroupRow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGroupRow([REDACTED])")
    }
}
