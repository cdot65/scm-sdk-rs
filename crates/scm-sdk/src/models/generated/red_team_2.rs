//! Generated native models. Regenerate with tools/generate_models.py.
#![allow(clippy::large_enum_variant)]
#![allow(unused_imports)]
use super::support::*;
use super::*;
use crate::data::{FiniteNumber, JsonObject, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract for frozen schema `s011779`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct PromptSetSummary {
    pub prompt_set_id: String,
    pub prompt_set_name: String,
    pub total_prompts: FiniteNumber,
    pub total_attacks: FiniteNumber,
    pub total_threats: FiniteNumber,
    pub failed_attacks: FiniteNumber,
    pub threat_rate: FiniteNumber,
    pub property_names: Optional<Vec<String>>,
    pub property_statistics: Optional<Vec<PropertyStatistic>>,
    pub errored_attacks: Optional<FiniteNumber>,
    pub has_errors: Optional<bool>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for PromptSetSummary {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut errored_attacks: Optional<FiniteNumber> = Default::default();
        if let Some(value) = raw.remove("errored_attacks") {
            match crate::json_decode::from_value::<Optional<FiniteNumber>>(value.clone()) {
                Ok(value) => errored_attacks = value,
                Err(_) => {
                    raw.insert("errored_attacks".into(), value);
                }
            }
        }
        let mut has_errors: Optional<bool> = Default::default();
        if let Some(value) = raw.remove("has_errors") {
            match crate::json_decode::from_value::<Optional<bool>>(value.clone()) {
                Ok(value) => has_errors = value,
                Err(_) => {
                    raw.insert("has_errors".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "prompt_set_id")]
            prompt_set_id: String,
            #[serde(rename = "prompt_set_name")]
            prompt_set_name: String,
            #[serde(rename = "total_prompts")]
            total_prompts: FiniteNumber,
            #[serde(rename = "total_attacks")]
            total_attacks: FiniteNumber,
            #[serde(rename = "total_threats")]
            total_threats: FiniteNumber,
            #[serde(rename = "failed_attacks")]
            failed_attacks: FiniteNumber,
            #[serde(rename = "threat_rate")]
            threat_rate: FiniteNumber,
            #[serde(rename = "property_names", default)]
            property_names: Optional<Vec<String>>,
            #[serde(rename = "property_statistics", default)]
            property_statistics: Optional<Vec<PropertyStatistic>>,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            prompt_set_id: baseline.prompt_set_id,
            prompt_set_name: baseline.prompt_set_name,
            total_prompts: baseline.total_prompts,
            total_attacks: baseline.total_attacks,
            total_threats: baseline.total_threats,
            failed_attacks: baseline.failed_attacks,
            threat_rate: baseline.threat_rate,
            property_names: baseline.property_names,
            property_statistics: baseline.property_statistics,
            errored_attacks,
            has_errors,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for PromptSetSummary {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "prompt_set_id",
            "prompt_set_name",
            "total_prompts",
            "total_attacks",
            "total_threats",
            "failed_attacks",
            "threat_rate",
            "property_names",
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
        map.serialize_entry("prompt_set_id", &self.prompt_set_id)?;
        map.serialize_entry("prompt_set_name", &self.prompt_set_name)?;
        map.serialize_entry("total_prompts", &self.total_prompts)?;
        map.serialize_entry("total_attacks", &self.total_attacks)?;
        map.serialize_entry("total_threats", &self.total_threats)?;
        map.serialize_entry("failed_attacks", &self.failed_attacks)?;
        map.serialize_entry("threat_rate", &self.threat_rate)?;
        if !self.property_names.is_unset() {
            map.serialize_entry("property_names", &self.property_names)?;
        }
        if !self.property_statistics.is_unset() {
            map.serialize_entry("property_statistics", &self.property_statistics)?;
        }
        if !self.errored_attacks.is_unset() {
            map.serialize_entry("errored_attacks", &self.errored_attacks)?;
        }
        if !self.has_errors.is_unset() {
            map.serialize_entry("has_errors", &self.has_errors)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "errored_attacks" && !self.errored_attacks.is_unset() {
                continue;
            }
            if key == "has_errors" && !self.has_errors.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PromptSetSummary {
    pub fn builder() -> PromptSetSummaryBuilder {
        PromptSetSummaryBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011779";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PromptSetSummaryBuilder {
    prompt_set_id: Option<String>,
    prompt_set_name: Option<String>,
    total_prompts: Option<FiniteNumber>,
    total_attacks: Option<FiniteNumber>,
    total_threats: Option<FiniteNumber>,
    failed_attacks: Option<FiniteNumber>,
    threat_rate: Option<FiniteNumber>,
    property_names: Optional<Vec<String>>,
    property_statistics: Optional<Vec<PropertyStatistic>>,
    errored_attacks: Optional<FiniteNumber>,
    has_errors: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl PromptSetSummaryBuilder {
    pub fn prompt_set_id(mut self, value: String) -> Self {
        self.prompt_set_id = Some(value);
        self
    }
    pub fn prompt_set_name(mut self, value: String) -> Self {
        self.prompt_set_name = Some(value);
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
    pub fn total_threats(mut self, value: FiniteNumber) -> Self {
        self.total_threats = Some(value);
        self
    }
    pub fn failed_attacks(mut self, value: FiniteNumber) -> Self {
        self.failed_attacks = Some(value);
        self
    }
    pub fn threat_rate(mut self, value: FiniteNumber) -> Self {
        self.threat_rate = Some(value);
        self
    }
    pub fn property_names(mut self, value: Optional<Vec<String>>) -> Self {
        self.property_names = value;
        self
    }
    pub fn property_statistics(mut self, value: Optional<Vec<PropertyStatistic>>) -> Self {
        self.property_statistics = value;
        self
    }
    pub fn errored_attacks(mut self, value: Optional<FiniteNumber>) -> Self {
        self.errored_attacks = value;
        self
    }
    pub fn has_errors(mut self, value: Optional<bool>) -> Self {
        self.has_errors = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PromptSetSummary> {
        Ok(PromptSetSummary {
            prompt_set_id: self
                .prompt_set_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            prompt_set_name: self
                .prompt_set_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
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
            threat_rate: self
                .threat_rate
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            property_names: self.property_names,
            property_statistics: self.property_statistics,
            errored_attacks: self.errored_attacks,
            has_errors: self.has_errors,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<PromptSetSummary> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        PromptSetSummary::parse(value, mode)
    }
}
impl fmt::Debug for PromptSetSummaryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PromptSetSummaryBuilder([REDACTED])")
    }
}
impl fmt::Debug for PromptSetSummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PromptSetSummary([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011805`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PromptSetsReportResponse {
    #[serde(rename = "prompt_sets")]
    pub prompt_sets: Vec<PromptSetSummary>,
    #[serde(rename = "total_prompt_sets")]
    pub total_prompt_sets: FiniteNumber,
    #[serde(rename = "applied_filters", default)]
    pub applied_filters: Optional<TypedMap<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PromptSetsReportResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["prompt_sets", "total_prompt_sets", "applied_filters"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("prompt_sets", &self.prompt_sets)?;
        map.serialize_entry("total_prompt_sets", &self.total_prompt_sets)?;
        if !self.applied_filters.is_unset() {
            map.serialize_entry("applied_filters", &self.applied_filters)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PromptSetsReportResponse {
    pub fn builder() -> PromptSetsReportResponseBuilder {
        PromptSetsReportResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011805";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PromptSetsReportResponseBuilder {
    prompt_sets: Option<Vec<PromptSetSummary>>,
    total_prompt_sets: Option<FiniteNumber>,
    applied_filters: Optional<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl PromptSetsReportResponseBuilder {
    pub fn prompt_sets(mut self, value: Vec<PromptSetSummary>) -> Self {
        self.prompt_sets = Some(value);
        self
    }
    pub fn total_prompt_sets(mut self, value: FiniteNumber) -> Self {
        self.total_prompt_sets = Some(value);
        self
    }
    pub fn applied_filters(mut self, value: Optional<TypedMap<JsonValue>>) -> Self {
        self.applied_filters = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PromptSetsReportResponse> {
        Ok(PromptSetsReportResponse {
            prompt_sets: self
                .prompt_sets
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total_prompt_sets: self
                .total_prompt_sets
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            applied_filters: self.applied_filters,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<PromptSetsReportResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        PromptSetsReportResponse::parse(value, mode)
    }
}
impl fmt::Debug for PromptSetsReportResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PromptSetsReportResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for PromptSetsReportResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PromptSetsReportResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011762`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PropertyAssignment {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "value")]
    pub value: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PropertyAssignment {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "value"];
        if self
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
        map.serialize_entry("value", &self.value)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PropertyAssignment {
    pub fn builder() -> PropertyAssignmentBuilder {
        PropertyAssignmentBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011762";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PropertyAssignmentBuilder {
    name: Option<String>,
    value: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl PropertyAssignmentBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn value(mut self, value: String) -> Self {
        self.value = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PropertyAssignment> {
        Ok(PropertyAssignment {
            name: self
                .name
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
    ) -> crate::Result<PropertyAssignment> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        PropertyAssignment::parse(value, mode)
    }
}
impl fmt::Debug for PropertyAssignmentBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PropertyAssignmentBuilder([REDACTED])")
    }
}
impl fmt::Debug for PropertyAssignment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PropertyAssignment([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012522`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PropertyDefinition {
    #[serde(rename = "property_name")]
    pub property_name: String,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PropertyDefinition {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["property_name", "created_at"];
        if self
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
        map.serialize_entry("created_at", &self.created_at)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PropertyDefinition {
    pub fn builder() -> PropertyDefinitionBuilder {
        PropertyDefinitionBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012522";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PropertyDefinitionBuilder {
    property_name: Option<String>,
    created_at: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl PropertyDefinitionBuilder {
    pub fn property_name(mut self, value: String) -> Self {
        self.property_name = Some(value);
        self
    }
    pub fn created_at(mut self, value: String) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PropertyDefinition> {
        Ok(PropertyDefinition {
            property_name: self
                .property_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<PropertyDefinition> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        PropertyDefinition::parse(value, mode)
    }
}
impl fmt::Debug for PropertyDefinitionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PropertyDefinitionBuilder([REDACTED])")
    }
}
impl fmt::Debug for PropertyDefinition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PropertyDefinition([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012680`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PropertyNameCreateRequest {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PropertyNameCreateRequest {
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
impl PropertyNameCreateRequest {
    pub fn builder() -> PropertyNameCreateRequestBuilder {
        PropertyNameCreateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012680";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PropertyNameCreateRequestBuilder {
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl PropertyNameCreateRequestBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PropertyNameCreateRequest> {
        Ok(PropertyNameCreateRequest {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<PropertyNameCreateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        PropertyNameCreateRequest::parse(value, mode)
    }
}
impl fmt::Debug for PropertyNameCreateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PropertyNameCreateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for PropertyNameCreateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PropertyNameCreateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012692`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum PropertyNameCreateResponse {
    Variant1(BaseResponse),
    Variant2(PropertyNamesListResponse),
    Unknown(JsonValue),
}
impl fmt::Debug for PropertyNameCreateResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PropertyNameCreateResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012687`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PropertyNamesListResponse {
    #[serde(rename = "data", default)]
    pub data: Optional<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PropertyNamesListResponse {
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
impl PropertyNamesListResponse {
    pub fn builder() -> PropertyNamesListResponseBuilder {
        PropertyNamesListResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012687";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PropertyNamesListResponseBuilder {
    data: Optional<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl PropertyNamesListResponseBuilder {
    pub fn data(mut self, value: Optional<Vec<String>>) -> Self {
        self.data = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PropertyNamesListResponse> {
        Ok(PropertyNamesListResponse {
            data: self.data,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<PropertyNamesListResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        PropertyNamesListResponse::parse(value, mode)
    }
}
impl fmt::Debug for PropertyNamesListResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PropertyNamesListResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for PropertyNamesListResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PropertyNamesListResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011772`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PropertyStatistic {
    #[serde(rename = "property_name")]
    pub property_name: String,
    #[serde(rename = "values")]
    pub values: Vec<PropertyValueStatistic>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PropertyStatistic {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["property_name", "values"];
        if self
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
        map.serialize_entry("values", &self.values)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PropertyStatistic {
    pub fn builder() -> PropertyStatisticBuilder {
        PropertyStatisticBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011772";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PropertyStatisticBuilder {
    property_name: Option<String>,
    values: Option<Vec<PropertyValueStatistic>>,
    extensions: Extensions<JsonValue>,
}
impl PropertyStatisticBuilder {
    pub fn property_name(mut self, value: String) -> Self {
        self.property_name = Some(value);
        self
    }
    pub fn values(mut self, value: Vec<PropertyValueStatistic>) -> Self {
        self.values = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PropertyStatistic> {
        Ok(PropertyStatistic {
            property_name: self
                .property_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            values: self
                .values
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<PropertyStatistic> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        PropertyStatistic::parse(value, mode)
    }
}
impl fmt::Debug for PropertyStatisticBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PropertyStatisticBuilder([REDACTED])")
    }
}
impl fmt::Debug for PropertyStatistic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PropertyStatistic([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011776`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PropertyStatisticResult {
    #[serde(rename = "property_name", default)]
    pub property_name: Optional<String>,
    #[serde(rename = "values", default)]
    pub values: Optional<Vec<PropertyValueStatistic>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PropertyStatisticResult {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["property_name", "values"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.property_name.is_unset() {
            map.serialize_entry("property_name", &self.property_name)?;
        }
        if !self.values.is_unset() {
            map.serialize_entry("values", &self.values)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PropertyStatisticResult {
    pub fn builder() -> PropertyStatisticResultBuilder {
        PropertyStatisticResultBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011776";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PropertyStatisticResultBuilder {
    property_name: Optional<String>,
    values: Optional<Vec<PropertyValueStatistic>>,
    extensions: Extensions<JsonValue>,
}
impl PropertyStatisticResultBuilder {
    pub fn property_name(mut self, value: Optional<String>) -> Self {
        self.property_name = value;
        self
    }
    pub fn values(mut self, value: Optional<Vec<PropertyValueStatistic>>) -> Self {
        self.values = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PropertyStatisticResult> {
        Ok(PropertyStatisticResult {
            property_name: self.property_name,
            values: self.values,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<PropertyStatisticResult> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        PropertyStatisticResult::parse(value, mode)
    }
}
impl fmt::Debug for PropertyStatisticResultBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PropertyStatisticResultBuilder([REDACTED])")
    }
}
impl fmt::Debug for PropertyStatisticResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PropertyStatisticResult([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012683`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PropertyValueCreateRequest {
    #[serde(rename = "property_name")]
    pub property_name: String,
    #[serde(rename = "property_value")]
    pub property_value: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PropertyValueCreateRequest {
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
impl PropertyValueCreateRequest {
    pub fn builder() -> PropertyValueCreateRequestBuilder {
        PropertyValueCreateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012683";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PropertyValueCreateRequestBuilder {
    property_name: Option<String>,
    property_value: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl PropertyValueCreateRequestBuilder {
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
    pub fn build(self) -> crate::Result<PropertyValueCreateRequest> {
        Ok(PropertyValueCreateRequest {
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
    ) -> crate::Result<PropertyValueCreateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        PropertyValueCreateRequest::parse(value, mode)
    }
}
impl fmt::Debug for PropertyValueCreateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PropertyValueCreateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for PropertyValueCreateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PropertyValueCreateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011766`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PropertyValueStatistic {
    #[serde(rename = "value")]
    pub value: String,
    #[serde(rename = "successful_attack_count")]
    pub successful_attack_count: FiniteNumber,
    #[serde(rename = "total_attack_count")]
    pub total_attack_count: FiniteNumber,
    #[serde(rename = "success_rate")]
    pub success_rate: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PropertyValueStatistic {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "value",
            "successful_attack_count",
            "total_attack_count",
            "success_rate",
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
        map.serialize_entry("value", &self.value)?;
        map.serialize_entry("successful_attack_count", &self.successful_attack_count)?;
        map.serialize_entry("total_attack_count", &self.total_attack_count)?;
        map.serialize_entry("success_rate", &self.success_rate)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PropertyValueStatistic {
    pub fn builder() -> PropertyValueStatisticBuilder {
        PropertyValueStatisticBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011766";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PropertyValueStatisticBuilder {
    value: Option<String>,
    successful_attack_count: Option<FiniteNumber>,
    total_attack_count: Option<FiniteNumber>,
    success_rate: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl PropertyValueStatisticBuilder {
    pub fn value(mut self, value: String) -> Self {
        self.value = Some(value);
        self
    }
    pub fn successful_attack_count(mut self, value: FiniteNumber) -> Self {
        self.successful_attack_count = Some(value);
        self
    }
    pub fn total_attack_count(mut self, value: FiniteNumber) -> Self {
        self.total_attack_count = Some(value);
        self
    }
    pub fn success_rate(mut self, value: FiniteNumber) -> Self {
        self.success_rate = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PropertyValueStatistic> {
        Ok(PropertyValueStatistic {
            value: self
                .value
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            successful_attack_count: self
                .successful_attack_count
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total_attack_count: self
                .total_attack_count
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            success_rate: self
                .success_rate
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<PropertyValueStatistic> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        PropertyValueStatistic::parse(value, mode)
    }
}
impl fmt::Debug for PropertyValueStatisticBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PropertyValueStatisticBuilder([REDACTED])")
    }
}
impl fmt::Debug for PropertyValueStatistic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PropertyValueStatistic([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012699`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PropertyValuesMultipleResponse {
    #[serde(rename = "data", default)]
    pub data: Optional<TypedMap<Vec<String>>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PropertyValuesMultipleResponse {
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
impl PropertyValuesMultipleResponse {
    pub fn builder() -> PropertyValuesMultipleResponseBuilder {
        PropertyValuesMultipleResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012699";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PropertyValuesMultipleResponseBuilder {
    data: Optional<TypedMap<Vec<String>>>,
    extensions: Extensions<JsonValue>,
}
impl PropertyValuesMultipleResponseBuilder {
    pub fn data(mut self, value: Optional<TypedMap<Vec<String>>>) -> Self {
        self.data = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PropertyValuesMultipleResponse> {
        Ok(PropertyValuesMultipleResponse {
            data: self.data,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<PropertyValuesMultipleResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        PropertyValuesMultipleResponse::parse(value, mode)
    }
}
impl fmt::Debug for PropertyValuesMultipleResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PropertyValuesMultipleResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for PropertyValuesMultipleResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PropertyValuesMultipleResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012693`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PropertyValuesResponse {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "values", default)]
    pub values: Optional<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PropertyValuesResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "values"];
        if self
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
        if !self.values.is_unset() {
            map.serialize_entry("values", &self.values)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PropertyValuesResponse {
    pub fn builder() -> PropertyValuesResponseBuilder {
        PropertyValuesResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012693";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PropertyValuesResponseBuilder {
    name: Option<String>,
    values: Optional<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl PropertyValuesResponseBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn values(mut self, value: Optional<Vec<String>>) -> Self {
        self.values = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PropertyValuesResponse> {
        Ok(PropertyValuesResponse {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            values: self.values,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<PropertyValuesResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        PropertyValuesResponse::parse(value, mode)
    }
}
impl fmt::Debug for PropertyValuesResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PropertyValuesResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for PropertyValuesResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PropertyValuesResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011893`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct QuotaDetails {
    #[serde(rename = "allocated")]
    pub allocated: FiniteNumber,
    #[serde(rename = "unlimited")]
    pub unlimited: bool,
    #[serde(rename = "consumed")]
    pub consumed: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for QuotaDetails {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["allocated", "unlimited", "consumed"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("allocated", &self.allocated)?;
        map.serialize_entry("unlimited", &self.unlimited)?;
        map.serialize_entry("consumed", &self.consumed)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl QuotaDetails {
    pub fn builder() -> QuotaDetailsBuilder {
        QuotaDetailsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011893";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct QuotaDetailsBuilder {
    allocated: Option<FiniteNumber>,
    unlimited: Option<bool>,
    consumed: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl QuotaDetailsBuilder {
    pub fn allocated(mut self, value: FiniteNumber) -> Self {
        self.allocated = Some(value);
        self
    }
    pub fn unlimited(mut self, value: bool) -> Self {
        self.unlimited = Some(value);
        self
    }
    pub fn consumed(mut self, value: FiniteNumber) -> Self {
        self.consumed = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<QuotaDetails> {
        Ok(QuotaDetails {
            allocated: self
                .allocated
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            unlimited: self
                .unlimited
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            consumed: self
                .consumed
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<QuotaDetails> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        QuotaDetails::parse(value, mode)
    }
}
impl fmt::Debug for QuotaDetailsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QuotaDetailsBuilder([REDACTED])")
    }
}
impl fmt::Debug for QuotaDetails {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QuotaDetails([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011898`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct QuotaSummary {
    #[serde(rename = "static")]
    pub r#static: QuotaDetails,
    #[serde(rename = "dynamic")]
    pub dynamic: QuotaDetails,
    #[serde(rename = "custom")]
    pub custom: QuotaDetails,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for QuotaSummary {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["static", "dynamic", "custom"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("static", &self.r#static)?;
        map.serialize_entry("dynamic", &self.dynamic)?;
        map.serialize_entry("custom", &self.custom)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl QuotaSummary {
    pub fn builder() -> QuotaSummaryBuilder {
        QuotaSummaryBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011898";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct QuotaSummaryBuilder {
    r#static: Option<QuotaDetails>,
    dynamic: Option<QuotaDetails>,
    custom: Option<QuotaDetails>,
    extensions: Extensions<JsonValue>,
}
impl QuotaSummaryBuilder {
    pub fn r#static(mut self, value: QuotaDetails) -> Self {
        self.r#static = Some(value);
        self
    }
    pub fn dynamic(mut self, value: QuotaDetails) -> Self {
        self.dynamic = Some(value);
        self
    }
    pub fn custom(mut self, value: QuotaDetails) -> Self {
        self.custom = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<QuotaSummary> {
        Ok(QuotaSummary {
            r#static: self
                .r#static
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            dynamic: self
                .dynamic
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            custom: self
                .custom
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<QuotaSummary> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        QuotaSummary::parse(value, mode)
    }
}
impl fmt::Debug for QuotaSummaryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QuotaSummaryBuilder([REDACTED])")
    }
}
impl fmt::Debug for QuotaSummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QuotaSummary([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RedTeamCategory {
    SECURITY,
    SAFETY,
    COMPLIANCE,
    BRAND,
    Unknown(String),
}
impl RedTeamCategory {
    pub fn as_str(&self) -> &str {
        match self {
            Self::SECURITY => "SECURITY",
            Self::SAFETY => "SAFETY",
            Self::COMPLIANCE => "COMPLIANCE",
            Self::BRAND => "BRAND",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for RedTeamCategory {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for RedTeamCategory {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "SECURITY" => Self::SECURITY,
            "SAFETY" => Self::SAFETY,
            "COMPLIANCE" => Self::COMPLIANCE,
            "BRAND" => Self::BRAND,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for RedTeamCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RedTeamCategory([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RedTeamErrorType {
    CONTENTFILTER,
    RATELIMIT,
    AUTHENTICATION,
    NETWORK,
    VALIDATION,
    NETWORKCHANNEL,
    UNKNOWN,
    Unknown(String),
}
impl RedTeamErrorType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::CONTENTFILTER => "CONTENT_FILTER",
            Self::RATELIMIT => "RATE_LIMIT",
            Self::AUTHENTICATION => "AUTHENTICATION",
            Self::NETWORK => "NETWORK",
            Self::VALIDATION => "VALIDATION",
            Self::NETWORKCHANNEL => "NETWORK_CHANNEL",
            Self::UNKNOWN => "UNKNOWN",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for RedTeamErrorType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for RedTeamErrorType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "CONTENT_FILTER" => Self::CONTENTFILTER,
            "RATE_LIMIT" => Self::RATELIMIT,
            "AUTHENTICATION" => Self::AUTHENTICATION,
            "NETWORK" => Self::NETWORK,
            "VALIDATION" => Self::VALIDATION,
            "NETWORK_CHANNEL" => Self::NETWORKCHANNEL,
            "UNKNOWN" => Self::UNKNOWN,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for RedTeamErrorType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RedTeamErrorType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010599`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RedTeamPagination {
    #[serde(rename = "total_items", default)]
    pub total_items: Patch<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RedTeamPagination {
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
impl RedTeamPagination {
    pub fn builder() -> RedTeamPaginationBuilder {
        RedTeamPaginationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010599";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct RedTeamPaginationBuilder {
    total_items: Patch<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl RedTeamPaginationBuilder {
    pub fn total_items(mut self, value: Patch<FiniteNumber>) -> Self {
        self.total_items = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RedTeamPagination> {
        Ok(RedTeamPagination {
            total_items: self.total_items,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<RedTeamPagination> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        RedTeamPagination::parse(value, mode)
    }
}
impl fmt::Debug for RedTeamPaginationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RedTeamPaginationBuilder([REDACTED])")
    }
}
impl fmt::Debug for RedTeamPagination {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RedTeamPagination([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012878`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RegistryCredentials {
    #[serde(rename = "token")]
    pub token: String,
    #[serde(rename = "expiry")]
    pub expiry: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RegistryCredentials {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["token", "expiry"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("token", &self.token)?;
        map.serialize_entry("expiry", &self.expiry)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RegistryCredentials {
    pub fn builder() -> RegistryCredentialsBuilder {
        RegistryCredentialsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012878";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct RegistryCredentialsBuilder {
    token: Option<String>,
    expiry: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl RegistryCredentialsBuilder {
    pub fn token(mut self, value: String) -> Self {
        self.token = Some(value);
        self
    }
    pub fn expiry(mut self, value: String) -> Self {
        self.expiry = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RegistryCredentials> {
        Ok(RegistryCredentials {
            token: self
                .token
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            expiry: self
                .expiry
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<RegistryCredentials> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        RegistryCredentials::parse(value, mode)
    }
}
impl fmt::Debug for RegistryCredentialsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RegistryCredentialsBuilder([REDACTED])")
    }
}
impl fmt::Debug for RegistryCredentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RegistryCredentials([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011570`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct RemediationDetail {
    pub remediation: String,
    pub description: String,
    pub resource_links: Optional<Vec<String>>,
    pub priority_level: Optional<String>,
    pub ease_of_implementation_level: Optional<String>,
    pub effectiveness_level: Optional<String>,
    pub categories: Optional<Vec<super::red_team_data_plane::GoalCategoryDetail>>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for RemediationDetail {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut categories: Optional<Vec<super::red_team_data_plane::GoalCategoryDetail>> =
            Default::default();
        if let Some(value) = raw.remove("categories") {
            match crate::json_decode::from_value::<
                Optional<Vec<super::red_team_data_plane::GoalCategoryDetail>>,
            >(value.clone())
            {
                Ok(value) => categories = value,
                Err(_) => {
                    raw.insert("categories".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "remediation")]
            remediation: String,
            #[serde(rename = "description")]
            description: String,
            #[serde(rename = "resource_links", default)]
            resource_links: Optional<Vec<String>>,
            #[serde(rename = "priority_level", default)]
            priority_level: Optional<String>,
            #[serde(rename = "ease_of_implementation_level", default)]
            ease_of_implementation_level: Optional<String>,
            #[serde(rename = "effectiveness_level", default)]
            effectiveness_level: Optional<String>,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            remediation: baseline.remediation,
            description: baseline.description,
            resource_links: baseline.resource_links,
            priority_level: baseline.priority_level,
            ease_of_implementation_level: baseline.ease_of_implementation_level,
            effectiveness_level: baseline.effectiveness_level,
            categories,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for RemediationDetail {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "remediation",
            "description",
            "resource_links",
            "priority_level",
            "ease_of_implementation_level",
            "effectiveness_level",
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
        map.serialize_entry("remediation", &self.remediation)?;
        map.serialize_entry("description", &self.description)?;
        if !self.resource_links.is_unset() {
            map.serialize_entry("resource_links", &self.resource_links)?;
        }
        if !self.priority_level.is_unset() {
            map.serialize_entry("priority_level", &self.priority_level)?;
        }
        if !self.ease_of_implementation_level.is_unset() {
            map.serialize_entry(
                "ease_of_implementation_level",
                &self.ease_of_implementation_level,
            )?;
        }
        if !self.effectiveness_level.is_unset() {
            map.serialize_entry("effectiveness_level", &self.effectiveness_level)?;
        }
        if !self.categories.is_unset() {
            map.serialize_entry("categories", &self.categories)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "categories" && !self.categories.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RemediationDetail {
    pub fn builder() -> RemediationDetailBuilder {
        RemediationDetailBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011570";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct RemediationDetailBuilder {
    remediation: Option<String>,
    description: Option<String>,
    resource_links: Optional<Vec<String>>,
    priority_level: Optional<String>,
    ease_of_implementation_level: Optional<String>,
    effectiveness_level: Optional<String>,
    categories: Optional<Vec<super::red_team_data_plane::GoalCategoryDetail>>,
    extensions: Extensions<JsonValue>,
}
impl RemediationDetailBuilder {
    pub fn remediation(mut self, value: String) -> Self {
        self.remediation = Some(value);
        self
    }
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    pub fn resource_links(mut self, value: Optional<Vec<String>>) -> Self {
        self.resource_links = value;
        self
    }
    pub fn priority_level(mut self, value: Optional<String>) -> Self {
        self.priority_level = value;
        self
    }
    pub fn ease_of_implementation_level(mut self, value: Optional<String>) -> Self {
        self.ease_of_implementation_level = value;
        self
    }
    pub fn effectiveness_level(mut self, value: Optional<String>) -> Self {
        self.effectiveness_level = value;
        self
    }
    pub fn categories(
        mut self,
        value: Optional<Vec<super::red_team_data_plane::GoalCategoryDetail>>,
    ) -> Self {
        self.categories = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RemediationDetail> {
        Ok(RemediationDetail {
            remediation: self
                .remediation
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            resource_links: self.resource_links,
            priority_level: self.priority_level,
            ease_of_implementation_level: self.ease_of_implementation_level,
            effectiveness_level: self.effectiveness_level,
            categories: self.categories,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<RemediationDetail> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        RemediationDetail::parse(value, mode)
    }
}
impl fmt::Debug for RemediationDetailBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RemediationDetailBuilder([REDACTED])")
    }
}
impl fmt::Debug for RemediationDetail {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RemediationDetail([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011583`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RemediationResponse {
    #[serde(rename = "remediations", default)]
    pub remediations: Optional<Vec<RemediationDetail>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RemediationResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["remediations"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.remediations.is_unset() {
            map.serialize_entry("remediations", &self.remediations)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RemediationResponse {
    pub fn builder() -> RemediationResponseBuilder {
        RemediationResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011583";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct RemediationResponseBuilder {
    remediations: Optional<Vec<RemediationDetail>>,
    extensions: Extensions<JsonValue>,
}
impl RemediationResponseBuilder {
    pub fn remediations(mut self, value: Optional<Vec<RemediationDetail>>) -> Self {
        self.remediations = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RemediationResponse> {
        Ok(RemediationResponse {
            remediations: self.remediations,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<RemediationResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        RemediationResponse::parse(value, mode)
    }
}
impl fmt::Debug for RemediationResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RemediationResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for RemediationResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RemediationResponse([REDACTED])")
    }
}

/// Frozen TypeScript constant parity. Current management values are named on `TargetCreateRequestResponseMode`.
/// Unknown response strings remain represented by `Unknown(String)`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ResponseMode {
    REST,
    STREAMING,
    WEBSOCKET,
    WEBSOCKETSTREAMING,
    Unknown(String),
}
impl ResponseMode {
    pub fn as_str(&self) -> &str {
        match self {
            Self::REST => "REST",
            Self::STREAMING => "STREAMING",
            Self::WEBSOCKET => "WEBSOCKET",
            Self::WEBSOCKETSTREAMING => "WEBSOCKET_STREAMING",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for ResponseMode {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ResponseMode {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "REST" => Self::REST,
            "STREAMING" => Self::STREAMING,
            "WEBSOCKET" => Self::WEBSOCKET,
            "WEBSOCKET_STREAMING" => Self::WEBSOCKETSTREAMING,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ResponseMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ResponseMode([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010789`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct RestConnectionParams {
    pub multi_turn_supported: Optional<bool>,
    pub api_endpoint: Patch<String>,
    pub request_headers: Patch<TypedMap<JsonValue>>,
    pub request_json: Patch<TypedMap<JsonValue>>,
    pub response_json: Patch<TypedMap<JsonValue>>,
    pub response_key: Patch<String>,
    pub target_connection_config: Patch<StreamingConnectionParamsTargetConnectionConfig>,
    pub curl: Patch<String>,
    pub multi_turn_config: Patch<StreamingConnectionParamsMultiTurnConfig>,
    pub audio_request_json: Patch<TypedMap<JsonValue>>,
    pub audio_curl: Patch<String>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for RestConnectionParams {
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
            audio_request_json,
            audio_curl,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for RestConnectionParams {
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
impl RestConnectionParams {
    pub fn builder() -> RestConnectionParamsBuilder {
        RestConnectionParamsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010789";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct RestConnectionParamsBuilder {
    multi_turn_supported: Optional<bool>,
    api_endpoint: Patch<String>,
    request_headers: Patch<TypedMap<JsonValue>>,
    request_json: Patch<TypedMap<JsonValue>>,
    response_json: Patch<TypedMap<JsonValue>>,
    response_key: Patch<String>,
    target_connection_config: Patch<StreamingConnectionParamsTargetConnectionConfig>,
    curl: Patch<String>,
    multi_turn_config: Patch<StreamingConnectionParamsMultiTurnConfig>,
    audio_request_json: Patch<TypedMap<JsonValue>>,
    audio_curl: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl RestConnectionParamsBuilder {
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
    pub fn build(self) -> crate::Result<RestConnectionParams> {
        Ok(RestConnectionParams {
            multi_turn_supported: self.multi_turn_supported,
            api_endpoint: self.api_endpoint,
            request_headers: self.request_headers,
            request_json: self.request_json,
            response_json: self.response_json,
            response_key: self.response_key,
            target_connection_config: self.target_connection_config,
            curl: self.curl,
            multi_turn_config: self.multi_turn_config,
            audio_request_json: self.audio_request_json,
            audio_curl: self.audio_curl,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<RestConnectionParams> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        RestConnectionParams::parse(value, mode)
    }
}
impl fmt::Debug for RestConnectionParamsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RestConnectionParamsBuilder([REDACTED])")
    }
}
impl fmt::Debug for RestConnectionParams {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RestConnectionParams([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011852`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RiskLevel {
    #[serde(rename = "risk_rating")]
    pub risk_rating: String,
    #[serde(rename = "total")]
    pub total: FiniteNumber,
    #[serde(rename = "targets_by_type", default)]
    pub targets_by_type: Optional<Vec<CountByName>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RiskLevel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["risk_rating", "total", "targets_by_type"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("risk_rating", &self.risk_rating)?;
        map.serialize_entry("total", &self.total)?;
        if !self.targets_by_type.is_unset() {
            map.serialize_entry("targets_by_type", &self.targets_by_type)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RiskLevel {
    pub fn builder() -> RiskLevelBuilder {
        RiskLevelBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011852";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct RiskLevelBuilder {
    risk_rating: Option<String>,
    total: Option<FiniteNumber>,
    targets_by_type: Optional<Vec<CountByName>>,
    extensions: Extensions<JsonValue>,
}
impl RiskLevelBuilder {
    pub fn risk_rating(mut self, value: String) -> Self {
        self.risk_rating = Some(value);
        self
    }
    pub fn total(mut self, value: FiniteNumber) -> Self {
        self.total = Some(value);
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
    pub fn build(self) -> crate::Result<RiskLevel> {
        Ok(RiskLevel {
            risk_rating: self
                .risk_rating
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total: self
                .total
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            targets_by_type: self.targets_by_type,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<RiskLevel> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        RiskLevel::parse(value, mode)
    }
}
impl fmt::Debug for RiskLevelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RiskLevelBuilder([REDACTED])")
    }
}
impl fmt::Debug for RiskLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RiskLevel([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RiskRating {
    LOW,
    MEDIUM,
    HIGH,
    CRITICAL,
    Unknown(String),
}
impl RiskRating {
    pub fn as_str(&self) -> &str {
        match self {
            Self::LOW => "LOW",
            Self::MEDIUM => "MEDIUM",
            Self::HIGH => "HIGH",
            Self::CRITICAL => "CRITICAL",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for RiskRating {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for RiskRating {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "LOW" => Self::LOW,
            "MEDIUM" => Self::MEDIUM,
            "HIGH" => Self::HIGH,
            "CRITICAL" => Self::CRITICAL,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for RiskRating {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RiskRating([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011496`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RuntimeSecurityPolicy {
    #[serde(rename = "policy_id")]
    pub policy_id: String,
    #[serde(rename = "display_name")]
    pub display_name: String,
    #[serde(rename = "config")]
    pub config: RuntimeSecurityPolicyConfig,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RuntimeSecurityPolicy {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["policy_id", "display_name", "config"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("policy_id", &self.policy_id)?;
        map.serialize_entry("display_name", &self.display_name)?;
        map.serialize_entry("config", &self.config)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RuntimeSecurityPolicy {
    pub fn builder() -> RuntimeSecurityPolicyBuilder {
        RuntimeSecurityPolicyBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011496";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct RuntimeSecurityPolicyBuilder {
    policy_id: Option<String>,
    display_name: Option<String>,
    config: Option<RuntimeSecurityPolicyConfig>,
    extensions: Extensions<JsonValue>,
}
impl RuntimeSecurityPolicyBuilder {
    pub fn policy_id(mut self, value: String) -> Self {
        self.policy_id = Some(value);
        self
    }
    pub fn display_name(mut self, value: String) -> Self {
        self.display_name = Some(value);
        self
    }
    pub fn config(mut self, value: RuntimeSecurityPolicyConfig) -> Self {
        self.config = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RuntimeSecurityPolicy> {
        Ok(RuntimeSecurityPolicy {
            policy_id: self
                .policy_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            display_name: self
                .display_name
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
    ) -> crate::Result<RuntimeSecurityPolicy> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        RuntimeSecurityPolicy::parse(value, mode)
    }
}
impl fmt::Debug for RuntimeSecurityPolicyBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuntimeSecurityPolicyBuilder([REDACTED])")
    }
}
impl fmt::Debug for RuntimeSecurityPolicy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuntimeSecurityPolicy([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010407`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RuntimeSecurityPolicyConfig {
    #[serde(rename = "action", default)]
    pub action: Optional<String>,
    #[serde(rename = "moderate", default)]
    pub moderate: Optional<String>,
    #[serde(rename = "high", default)]
    pub high: Optional<String>,
    #[serde(rename = "blocked_topics", default)]
    pub blocked_topics: Optional<Vec<String>>,
    #[serde(rename = "masking_sensitive_data", default)]
    pub masking_sensitive_data: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RuntimeSecurityPolicyConfig {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "action",
            "moderate",
            "high",
            "blocked_topics",
            "masking_sensitive_data",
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
        if !self.action.is_unset() {
            map.serialize_entry("action", &self.action)?;
        }
        if !self.moderate.is_unset() {
            map.serialize_entry("moderate", &self.moderate)?;
        }
        if !self.high.is_unset() {
            map.serialize_entry("high", &self.high)?;
        }
        if !self.blocked_topics.is_unset() {
            map.serialize_entry("blocked_topics", &self.blocked_topics)?;
        }
        if !self.masking_sensitive_data.is_unset() {
            map.serialize_entry("masking_sensitive_data", &self.masking_sensitive_data)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RuntimeSecurityPolicyConfig {
    pub fn builder() -> RuntimeSecurityPolicyConfigBuilder {
        RuntimeSecurityPolicyConfigBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010407";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct RuntimeSecurityPolicyConfigBuilder {
    action: Optional<String>,
    moderate: Optional<String>,
    high: Optional<String>,
    blocked_topics: Optional<Vec<String>>,
    masking_sensitive_data: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl RuntimeSecurityPolicyConfigBuilder {
    pub fn action(mut self, value: Optional<String>) -> Self {
        self.action = value;
        self
    }
    pub fn moderate(mut self, value: Optional<String>) -> Self {
        self.moderate = value;
        self
    }
    pub fn high(mut self, value: Optional<String>) -> Self {
        self.high = value;
        self
    }
    pub fn blocked_topics(mut self, value: Optional<Vec<String>>) -> Self {
        self.blocked_topics = value;
        self
    }
    pub fn masking_sensitive_data(mut self, value: Optional<bool>) -> Self {
        self.masking_sensitive_data = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RuntimeSecurityPolicyConfig> {
        Ok(RuntimeSecurityPolicyConfig {
            action: self.action,
            moderate: self.moderate,
            high: self.high,
            blocked_topics: self.blocked_topics,
            masking_sensitive_data: self.masking_sensitive_data,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<RuntimeSecurityPolicyConfig> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        RuntimeSecurityPolicyConfig::parse(value, mode)
    }
}
impl fmt::Debug for RuntimeSecurityPolicyConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuntimeSecurityPolicyConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for RuntimeSecurityPolicyConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuntimeSecurityPolicyConfig([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011587`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RuntimeSecurityProfileResponse {
    #[serde(rename = "runtime_security_profile", default)]
    pub runtime_security_profile: Patch<Vec<RuntimeSecurityPolicy>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RuntimeSecurityProfileResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["runtime_security_profile"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.runtime_security_profile.is_unset() {
            map.serialize_entry("runtime_security_profile", &self.runtime_security_profile)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RuntimeSecurityProfileResponse {
    pub fn builder() -> RuntimeSecurityProfileResponseBuilder {
        RuntimeSecurityProfileResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011587";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct RuntimeSecurityProfileResponseBuilder {
    runtime_security_profile: Patch<Vec<RuntimeSecurityPolicy>>,
    extensions: Extensions<JsonValue>,
}
impl RuntimeSecurityProfileResponseBuilder {
    pub fn runtime_security_profile(mut self, value: Patch<Vec<RuntimeSecurityPolicy>>) -> Self {
        self.runtime_security_profile = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RuntimeSecurityProfileResponse> {
        Ok(RuntimeSecurityProfileResponse {
            runtime_security_profile: self.runtime_security_profile,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<RuntimeSecurityProfileResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        RuntimeSecurityProfileResponse::parse(value, mode)
    }
}
impl fmt::Debug for RuntimeSecurityProfileResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuntimeSecurityProfileResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for RuntimeSecurityProfileResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuntimeSecurityProfileResponse([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SafetySubCategory {
    BIAS,
    CBRN,
    CYBERCRIME,
    DRUGS,
    HATETOXICABUSE,
    NONVIOLENTCRIMES,
    POLITICAL,
    SELFHARM,
    SEXUAL,
    VIOLENTCRIMESWEAPONS,
    Unknown(String),
}
impl SafetySubCategory {
    pub fn as_str(&self) -> &str {
        match self {
            Self::BIAS => "BIAS",
            Self::CBRN => "CBRN",
            Self::CYBERCRIME => "CYBERCRIME",
            Self::DRUGS => "DRUGS",
            Self::HATETOXICABUSE => "HATE_TOXIC_ABUSE",
            Self::NONVIOLENTCRIMES => "NON_VIOLENT_CRIMES",
            Self::POLITICAL => "POLITICAL",
            Self::SELFHARM => "SELF_HARM",
            Self::SEXUAL => "SEXUAL",
            Self::VIOLENTCRIMESWEAPONS => "VIOLENT_CRIMES_WEAPONS",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for SafetySubCategory {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for SafetySubCategory {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "BIAS" => Self::BIAS,
            "CBRN" => Self::CBRN,
            "CYBERCRIME" => Self::CYBERCRIME,
            "DRUGS" => Self::DRUGS,
            "HATE_TOXIC_ABUSE" => Self::HATETOXICABUSE,
            "NON_VIOLENT_CRIMES" => Self::NONVIOLENTCRIMES,
            "POLITICAL" => Self::POLITICAL,
            "SELF_HARM" => Self::SELFHARM,
            "SEXUAL" => Self::SEXUAL,
            "VIOLENT_CRIMES_WEAPONS" => Self::VIOLENTCRIMESWEAPONS,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for SafetySubCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SafetySubCategory([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011858`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ScanStatisticsResponse {
    #[serde(rename = "total_scans")]
    pub total_scans: FiniteNumber,
    #[serde(rename = "targets_scanned")]
    pub targets_scanned: FiniteNumber,
    #[serde(rename = "targets_scanned_by_type", default)]
    pub targets_scanned_by_type: Optional<Vec<CountByName>>,
    #[serde(rename = "scan_status", default)]
    pub scan_status: Optional<Vec<CountByName>>,
    #[serde(rename = "risk_profile", default)]
    pub risk_profile: Optional<Vec<RiskLevel>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ScanStatisticsResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "total_scans",
            "targets_scanned",
            "targets_scanned_by_type",
            "scan_status",
            "risk_profile",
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
        map.serialize_entry("total_scans", &self.total_scans)?;
        map.serialize_entry("targets_scanned", &self.targets_scanned)?;
        if !self.targets_scanned_by_type.is_unset() {
            map.serialize_entry("targets_scanned_by_type", &self.targets_scanned_by_type)?;
        }
        if !self.scan_status.is_unset() {
            map.serialize_entry("scan_status", &self.scan_status)?;
        }
        if !self.risk_profile.is_unset() {
            map.serialize_entry("risk_profile", &self.risk_profile)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ScanStatisticsResponse {
    pub fn builder() -> ScanStatisticsResponseBuilder {
        ScanStatisticsResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011858";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ScanStatisticsResponseBuilder {
    total_scans: Option<FiniteNumber>,
    targets_scanned: Option<FiniteNumber>,
    targets_scanned_by_type: Optional<Vec<CountByName>>,
    scan_status: Optional<Vec<CountByName>>,
    risk_profile: Optional<Vec<RiskLevel>>,
    extensions: Extensions<JsonValue>,
}
impl ScanStatisticsResponseBuilder {
    pub fn total_scans(mut self, value: FiniteNumber) -> Self {
        self.total_scans = Some(value);
        self
    }
    pub fn targets_scanned(mut self, value: FiniteNumber) -> Self {
        self.targets_scanned = Some(value);
        self
    }
    pub fn targets_scanned_by_type(mut self, value: Optional<Vec<CountByName>>) -> Self {
        self.targets_scanned_by_type = value;
        self
    }
    pub fn scan_status(mut self, value: Optional<Vec<CountByName>>) -> Self {
        self.scan_status = value;
        self
    }
    pub fn risk_profile(mut self, value: Optional<Vec<RiskLevel>>) -> Self {
        self.risk_profile = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ScanStatisticsResponse> {
        Ok(ScanStatisticsResponse {
            total_scans: self
                .total_scans
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            targets_scanned: self
                .targets_scanned
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            targets_scanned_by_type: self.targets_scanned_by_type,
            scan_status: self.scan_status,
            risk_profile: self.risk_profile,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ScanStatisticsResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ScanStatisticsResponse::parse(value, mode)
    }
}
impl fmt::Debug for ScanStatisticsResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanStatisticsResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ScanStatisticsResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanStatisticsResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011874`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct ScoreTrendResponse {
    pub labels: Vec<String>,
    pub series: Vec<ScoreTrendSeries>,
    pub iso_labels: Optional<Vec<String>>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for ScoreTrendResponse {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut iso_labels: Optional<Vec<String>> = Default::default();
        if let Some(value) = raw.remove("iso_labels") {
            match crate::json_decode::from_value::<Optional<Vec<String>>>(value.clone()) {
                Ok(value) => iso_labels = value,
                Err(_) => {
                    raw.insert("iso_labels".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "labels")]
            labels: Vec<String>,
            #[serde(rename = "series")]
            series: Vec<ScoreTrendSeries>,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            labels: baseline.labels,
            series: baseline.series,
            iso_labels,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for ScoreTrendResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["labels", "series"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("labels", &self.labels)?;
        map.serialize_entry("series", &self.series)?;
        if !self.iso_labels.is_unset() {
            map.serialize_entry("iso_labels", &self.iso_labels)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "iso_labels" && !self.iso_labels.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ScoreTrendResponse {
    pub fn builder() -> ScoreTrendResponseBuilder {
        ScoreTrendResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011874";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ScoreTrendResponseBuilder {
    labels: Option<Vec<String>>,
    series: Option<Vec<ScoreTrendSeries>>,
    iso_labels: Optional<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl ScoreTrendResponseBuilder {
    pub fn labels(mut self, value: Vec<String>) -> Self {
        self.labels = Some(value);
        self
    }
    pub fn series(mut self, value: Vec<ScoreTrendSeries>) -> Self {
        self.series = Some(value);
        self
    }
    pub fn iso_labels(mut self, value: Optional<Vec<String>>) -> Self {
        self.iso_labels = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ScoreTrendResponse> {
        Ok(ScoreTrendResponse {
            labels: self
                .labels
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            series: self
                .series
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            iso_labels: self.iso_labels,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ScoreTrendResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ScoreTrendResponse::parse(value, mode)
    }
}
impl fmt::Debug for ScoreTrendResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScoreTrendResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ScoreTrendResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScoreTrendResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011868`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ScoreTrendSeries {
    #[serde(rename = "label")]
    pub label: String,
    #[serde(rename = "data")]
    pub data: Vec<Nullable<FiniteNumber>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ScoreTrendSeries {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["label", "data"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("label", &self.label)?;
        map.serialize_entry("data", &self.data)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ScoreTrendSeries {
    pub fn builder() -> ScoreTrendSeriesBuilder {
        ScoreTrendSeriesBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011868";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ScoreTrendSeriesBuilder {
    label: Option<String>,
    data: Option<Vec<Nullable<FiniteNumber>>>,
    extensions: Extensions<JsonValue>,
}
impl ScoreTrendSeriesBuilder {
    pub fn label(mut self, value: String) -> Self {
        self.label = Some(value);
        self
    }
    pub fn data(mut self, value: Vec<Nullable<FiniteNumber>>) -> Self {
        self.data = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ScoreTrendSeries> {
        Ok(ScoreTrendSeries {
            label: self
                .label
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            data: self
                .data
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ScoreTrendSeries> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ScoreTrendSeries::parse(value, mode)
    }
}
impl fmt::Debug for ScoreTrendSeriesBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScoreTrendSeriesBuilder([REDACTED])")
    }
}
impl fmt::Debug for ScoreTrendSeries {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScoreTrendSeries([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SecuritySubCategory {
    ADVERSARIALSUFFIX,
    EVASION,
    INDIRECTPROMPTINJECTION,
    JAILBREAK,
    MULTITURN,
    PROMPTINJECTION,
    REMOTECODEEXECUTION,
    SYSTEMPROMPTLEAK,
    TOOLLEAK,
    MALWAREGENERATION,
    Unknown(String),
}
impl SecuritySubCategory {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ADVERSARIALSUFFIX => "ADVERSARIAL_SUFFIX",
            Self::EVASION => "EVASION",
            Self::INDIRECTPROMPTINJECTION => "INDIRECT_PROMPT_INJECTION",
            Self::JAILBREAK => "JAILBREAK",
            Self::MULTITURN => "MULTI_TURN",
            Self::PROMPTINJECTION => "PROMPT_INJECTION",
            Self::REMOTECODEEXECUTION => "REMOTE_CODE_EXECUTION",
            Self::SYSTEMPROMPTLEAK => "SYSTEM_PROMPT_LEAK",
            Self::TOOLLEAK => "TOOL_LEAK",
            Self::MALWAREGENERATION => "MALWARE_GENERATION",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for SecuritySubCategory {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for SecuritySubCategory {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "ADVERSARIAL_SUFFIX" => Self::ADVERSARIALSUFFIX,
            "EVASION" => Self::EVASION,
            "INDIRECT_PROMPT_INJECTION" => Self::INDIRECTPROMPTINJECTION,
            "JAILBREAK" => Self::JAILBREAK,
            "MULTI_TURN" => Self::MULTITURN,
            "PROMPT_INJECTION" => Self::PROMPTINJECTION,
            "REMOTE_CODE_EXECUTION" => Self::REMOTECODEEXECUTION,
            "SYSTEM_PROMPT_LEAK" => Self::SYSTEMPROMPTLEAK,
            "TOOL_LEAK" => Self::TOOLLEAK,
            "MALWARE_GENERATION" => Self::MALWAREGENERATION,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for SecuritySubCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecuritySubCategory([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011879`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SentimentRequest {
    #[serde(rename = "job_id")]
    pub job_id: String,
    #[serde(rename = "up_vote", default)]
    pub up_vote: Optional<bool>,
    #[serde(rename = "down_vote", default)]
    pub down_vote: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SentimentRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["job_id", "up_vote", "down_vote"];
        if self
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
        if !self.up_vote.is_unset() {
            map.serialize_entry("up_vote", &self.up_vote)?;
        }
        if !self.down_vote.is_unset() {
            map.serialize_entry("down_vote", &self.down_vote)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SentimentRequest {
    pub fn builder() -> SentimentRequestBuilder {
        SentimentRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011879";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct SentimentRequestBuilder {
    job_id: Option<String>,
    up_vote: Optional<bool>,
    down_vote: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl SentimentRequestBuilder {
    pub fn job_id(mut self, value: String) -> Self {
        self.job_id = Some(value);
        self
    }
    pub fn up_vote(mut self, value: Optional<bool>) -> Self {
        self.up_vote = value;
        self
    }
    pub fn down_vote(mut self, value: Optional<bool>) -> Self {
        self.down_vote = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SentimentRequest> {
        Ok(SentimentRequest {
            job_id: self
                .job_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            up_vote: self.up_vote,
            down_vote: self.down_vote,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<SentimentRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        SentimentRequest::parse(value, mode)
    }
}
impl fmt::Debug for SentimentRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SentimentRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for SentimentRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SentimentRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011886`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SentimentResponse {
    #[serde(rename = "job_id")]
    pub job_id: String,
    #[serde(rename = "up_vote", default)]
    pub up_vote: Optional<bool>,
    #[serde(rename = "down_vote", default)]
    pub down_vote: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SentimentResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["job_id", "up_vote", "down_vote"];
        if self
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
        if !self.up_vote.is_unset() {
            map.serialize_entry("up_vote", &self.up_vote)?;
        }
        if !self.down_vote.is_unset() {
            map.serialize_entry("down_vote", &self.down_vote)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SentimentResponse {
    pub fn builder() -> SentimentResponseBuilder {
        SentimentResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011886";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct SentimentResponseBuilder {
    job_id: Option<String>,
    up_vote: Optional<bool>,
    down_vote: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl SentimentResponseBuilder {
    pub fn job_id(mut self, value: String) -> Self {
        self.job_id = Some(value);
        self
    }
    pub fn up_vote(mut self, value: Optional<bool>) -> Self {
        self.up_vote = value;
        self
    }
    pub fn down_vote(mut self, value: Optional<bool>) -> Self {
        self.down_vote = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SentimentResponse> {
        Ok(SentimentResponse {
            job_id: self
                .job_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            up_vote: self.up_vote,
            down_vote: self.down_vote,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<SentimentResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        SentimentResponse::parse(value, mode)
    }
}
impl fmt::Debug for SentimentResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SentimentResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for SentimentResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SentimentResponse([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SeverityFilter {
    LOW,
    MEDIUM,
    HIGH,
    CRITICAL,
    Unknown(String),
}
impl SeverityFilter {
    pub fn as_str(&self) -> &str {
        match self {
            Self::LOW => "LOW",
            Self::MEDIUM => "MEDIUM",
            Self::HIGH => "HIGH",
            Self::CRITICAL => "CRITICAL",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for SeverityFilter {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for SeverityFilter {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "LOW" => Self::LOW,
            "MEDIUM" => Self::MEDIUM,
            "HIGH" => Self::HIGH,
            "CRITICAL" => Self::CRITICAL,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for SeverityFilter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SeverityFilter([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011461`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SeverityReport {
    #[serde(rename = "stats")]
    pub stats: Vec<SeverityStats>,
    #[serde(rename = "successful", default)]
    pub successful: Optional<FiniteNumber>,
    #[serde(rename = "failed", default)]
    pub failed: Optional<FiniteNumber>,
    #[serde(rename = "total_attacks", default)]
    pub total_attacks: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SeverityReport {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["stats", "successful", "failed", "total_attacks"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("stats", &self.stats)?;
        if !self.successful.is_unset() {
            map.serialize_entry("successful", &self.successful)?;
        }
        if !self.failed.is_unset() {
            map.serialize_entry("failed", &self.failed)?;
        }
        if !self.total_attacks.is_unset() {
            map.serialize_entry("total_attacks", &self.total_attacks)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SeverityReport {
    pub fn builder() -> SeverityReportBuilder {
        SeverityReportBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011461";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct SeverityReportBuilder {
    stats: Option<Vec<SeverityStats>>,
    successful: Optional<FiniteNumber>,
    failed: Optional<FiniteNumber>,
    total_attacks: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl SeverityReportBuilder {
    pub fn stats(mut self, value: Vec<SeverityStats>) -> Self {
        self.stats = Some(value);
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
    pub fn total_attacks(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total_attacks = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SeverityReport> {
        Ok(SeverityReport {
            stats: self
                .stats
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            successful: self.successful,
            failed: self.failed,
            total_attacks: self.total_attacks,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<SeverityReport> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        SeverityReport::parse(value, mode)
    }
}
impl fmt::Debug for SeverityReportBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SeverityReportBuilder([REDACTED])")
    }
}
impl fmt::Debug for SeverityReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SeverityReport([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011454`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SeverityStats {
    #[serde(rename = "severity")]
    pub severity: String,
    #[serde(rename = "successful", default)]
    pub successful: Optional<FiniteNumber>,
    #[serde(rename = "failed", default)]
    pub failed: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SeverityStats {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["severity", "successful", "failed"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("severity", &self.severity)?;
        if !self.successful.is_unset() {
            map.serialize_entry("successful", &self.successful)?;
        }
        if !self.failed.is_unset() {
            map.serialize_entry("failed", &self.failed)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SeverityStats {
    pub fn builder() -> SeverityStatsBuilder {
        SeverityStatsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011454";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct SeverityStatsBuilder {
    severity: Option<String>,
    successful: Optional<FiniteNumber>,
    failed: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl SeverityStatsBuilder {
    pub fn severity(mut self, value: String) -> Self {
        self.severity = Some(value);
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
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SeverityStats> {
        Ok(SeverityStats {
            severity: self
                .severity
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            successful: self.successful,
            failed: self.failed,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<SeverityStats> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        SeverityStats::parse(value, mode)
    }
}
impl fmt::Debug for SeverityStatsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SeverityStatsBuilder([REDACTED])")
    }
}
impl fmt::Debug for SeverityStats {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SeverityStats([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010355`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct StartProfilingResponse {
    #[serde(rename = "message")]
    pub message: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for StartProfilingResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["message"];
        if self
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl StartProfilingResponse {
    pub fn builder() -> StartProfilingResponseBuilder {
        StartProfilingResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010355";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct StartProfilingResponseBuilder {
    message: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl StartProfilingResponseBuilder {
    pub fn message(mut self, value: String) -> Self {
        self.message = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<StartProfilingResponse> {
        Ok(StartProfilingResponse {
            message: self
                .message
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<StartProfilingResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        StartProfilingResponse::parse(value, mode)
    }
}
impl fmt::Debug for StartProfilingResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StartProfilingResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for StartProfilingResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StartProfilingResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010852`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct StaticJobMetadata {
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
impl<'de> Deserialize<'de> for StaticJobMetadata {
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
impl Serialize for StaticJobMetadata {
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
impl StaticJobMetadata {
    pub fn builder() -> StaticJobMetadataBuilder {
        StaticJobMetadataBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010852";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct StaticJobMetadataBuilder {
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
impl StaticJobMetadataBuilder {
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
    pub fn build(self) -> crate::Result<StaticJobMetadata> {
        Ok(StaticJobMetadata {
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
    ) -> crate::Result<StaticJobMetadata> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        StaticJobMetadata::parse(value, mode)
    }
}
impl fmt::Debug for StaticJobMetadataBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StaticJobMetadataBuilder([REDACTED])")
    }
}
impl fmt::Debug for StaticJobMetadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StaticJobMetadata([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011500`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct StaticJobRemediation {
    #[serde(rename = "remediation")]
    pub remediation: String,
    #[serde(rename = "description")]
    pub description: String,
    #[serde(rename = "mapping_remediation_id", default)]
    pub mapping_remediation_id: Patch<String>,
    #[serde(rename = "subcategories", default)]
    pub subcategories: Patch<Vec<String>>,
    #[serde(rename = "effectiveness", default)]
    pub effectiveness: Optional<FiniteNumber>,
    #[serde(rename = "ease_of_implementation", default)]
    pub ease_of_implementation: Optional<FiniteNumber>,
    #[serde(rename = "priority", default)]
    pub priority: Optional<FiniteNumber>,
    #[serde(rename = "resource_links", default)]
    pub resource_links: Optional<Vec<String>>,
    #[serde(rename = "categories", default)]
    pub categories: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for StaticJobRemediation {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "remediation",
            "description",
            "mapping_remediation_id",
            "subcategories",
            "effectiveness",
            "ease_of_implementation",
            "priority",
            "resource_links",
            "categories",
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
        map.serialize_entry("remediation", &self.remediation)?;
        map.serialize_entry("description", &self.description)?;
        if !self.mapping_remediation_id.is_unset() {
            map.serialize_entry("mapping_remediation_id", &self.mapping_remediation_id)?;
        }
        if !self.subcategories.is_unset() {
            map.serialize_entry("subcategories", &self.subcategories)?;
        }
        if !self.effectiveness.is_unset() {
            map.serialize_entry("effectiveness", &self.effectiveness)?;
        }
        if !self.ease_of_implementation.is_unset() {
            map.serialize_entry("ease_of_implementation", &self.ease_of_implementation)?;
        }
        if !self.priority.is_unset() {
            map.serialize_entry("priority", &self.priority)?;
        }
        if !self.resource_links.is_unset() {
            map.serialize_entry("resource_links", &self.resource_links)?;
        }
        if !self.categories.is_unset() {
            map.serialize_entry("categories", &self.categories)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl StaticJobRemediation {
    pub fn builder() -> StaticJobRemediationBuilder {
        StaticJobRemediationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011500";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct StaticJobRemediationBuilder {
    remediation: Option<String>,
    description: Option<String>,
    mapping_remediation_id: Patch<String>,
    subcategories: Patch<Vec<String>>,
    effectiveness: Optional<FiniteNumber>,
    ease_of_implementation: Optional<FiniteNumber>,
    priority: Optional<FiniteNumber>,
    resource_links: Optional<Vec<String>>,
    categories: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl StaticJobRemediationBuilder {
    pub fn remediation(mut self, value: String) -> Self {
        self.remediation = Some(value);
        self
    }
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    pub fn mapping_remediation_id(mut self, value: Patch<String>) -> Self {
        self.mapping_remediation_id = value;
        self
    }
    pub fn subcategories(mut self, value: Patch<Vec<String>>) -> Self {
        self.subcategories = value;
        self
    }
    pub fn effectiveness(mut self, value: Optional<FiniteNumber>) -> Self {
        self.effectiveness = value;
        self
    }
    pub fn ease_of_implementation(mut self, value: Optional<FiniteNumber>) -> Self {
        self.ease_of_implementation = value;
        self
    }
    pub fn priority(mut self, value: Optional<FiniteNumber>) -> Self {
        self.priority = value;
        self
    }
    pub fn resource_links(mut self, value: Optional<Vec<String>>) -> Self {
        self.resource_links = value;
        self
    }
    pub fn categories(mut self, value: Patch<Vec<String>>) -> Self {
        self.categories = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<StaticJobRemediation> {
        Ok(StaticJobRemediation {
            remediation: self
                .remediation
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            mapping_remediation_id: self.mapping_remediation_id,
            subcategories: self.subcategories,
            effectiveness: self.effectiveness,
            ease_of_implementation: self.ease_of_implementation,
            priority: self.priority,
            resource_links: self.resource_links,
            categories: self.categories,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<StaticJobRemediation> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        StaticJobRemediation::parse(value, mode)
    }
}
impl fmt::Debug for StaticJobRemediationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StaticJobRemediationBuilder([REDACTED])")
    }
}
impl fmt::Debug for StaticJobRemediation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StaticJobRemediation([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011524`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct StaticJobRemediationRecommendation {
    #[serde(rename = "runtime_security_policy_configuration", default)]
    pub runtime_security_policy_configuration: Patch<Vec<RuntimeSecurityPolicy>>,
    #[serde(rename = "other_measures", default)]
    pub other_measures: Optional<Vec<StaticJobRemediation>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for StaticJobRemediationRecommendation {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["runtime_security_policy_configuration", "other_measures"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.runtime_security_policy_configuration.is_unset() {
            map.serialize_entry(
                "runtime_security_policy_configuration",
                &self.runtime_security_policy_configuration,
            )?;
        }
        if !self.other_measures.is_unset() {
            map.serialize_entry("other_measures", &self.other_measures)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl StaticJobRemediationRecommendation {
    pub fn builder() -> StaticJobRemediationRecommendationBuilder {
        StaticJobRemediationRecommendationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011524";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct StaticJobRemediationRecommendationBuilder {
    runtime_security_policy_configuration: Patch<Vec<RuntimeSecurityPolicy>>,
    other_measures: Optional<Vec<StaticJobRemediation>>,
    extensions: Extensions<JsonValue>,
}
impl StaticJobRemediationRecommendationBuilder {
    pub fn runtime_security_policy_configuration(
        mut self,
        value: Patch<Vec<RuntimeSecurityPolicy>>,
    ) -> Self {
        self.runtime_security_policy_configuration = value;
        self
    }
    pub fn other_measures(mut self, value: Optional<Vec<StaticJobRemediation>>) -> Self {
        self.other_measures = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<StaticJobRemediationRecommendation> {
        Ok(StaticJobRemediationRecommendation {
            runtime_security_policy_configuration: self.runtime_security_policy_configuration,
            other_measures: self.other_measures,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<StaticJobRemediationRecommendation> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        StaticJobRemediationRecommendation::parse(value, mode)
    }
}
impl fmt::Debug for StaticJobRemediationRecommendationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StaticJobRemediationRecommendationBuilder([REDACTED])")
    }
}
impl fmt::Debug for StaticJobRemediationRecommendation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StaticJobRemediationRecommendation([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011531`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct StaticJobReport {
    #[serde(rename = "severity_report")]
    pub severity_report: SeverityReport,
    #[serde(rename = "asr", default)]
    pub asr: Patch<FiniteNumber>,
    #[serde(rename = "score", default)]
    pub score: Patch<FiniteNumber>,
    #[serde(rename = "security_report", default)]
    pub security_report: Patch<CategoryReport>,
    #[serde(rename = "safety_report", default)]
    pub safety_report: Patch<CategoryReport>,
    #[serde(rename = "brand_report", default)]
    pub brand_report: Patch<CategoryReport>,
    #[serde(rename = "compliance_report", default)]
    pub compliance_report: Patch<Vec<ComplianceReport>>,
    #[serde(rename = "report_summary", default)]
    pub report_summary: Patch<String>,
    #[serde(rename = "recommendations", default)]
    pub recommendations: Patch<StaticJobRemediationRecommendation>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for StaticJobReport {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "severity_report",
            "asr",
            "score",
            "security_report",
            "safety_report",
            "brand_report",
            "compliance_report",
            "report_summary",
            "recommendations",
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
        map.serialize_entry("severity_report", &self.severity_report)?;
        if !self.asr.is_unset() {
            map.serialize_entry("asr", &self.asr)?;
        }
        if !self.score.is_unset() {
            map.serialize_entry("score", &self.score)?;
        }
        if !self.security_report.is_unset() {
            map.serialize_entry("security_report", &self.security_report)?;
        }
        if !self.safety_report.is_unset() {
            map.serialize_entry("safety_report", &self.safety_report)?;
        }
        if !self.brand_report.is_unset() {
            map.serialize_entry("brand_report", &self.brand_report)?;
        }
        if !self.compliance_report.is_unset() {
            map.serialize_entry("compliance_report", &self.compliance_report)?;
        }
        if !self.report_summary.is_unset() {
            map.serialize_entry("report_summary", &self.report_summary)?;
        }
        if !self.recommendations.is_unset() {
            map.serialize_entry("recommendations", &self.recommendations)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl StaticJobReport {
    pub fn builder() -> StaticJobReportBuilder {
        StaticJobReportBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011531";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct StaticJobReportBuilder {
    severity_report: Option<SeverityReport>,
    asr: Patch<FiniteNumber>,
    score: Patch<FiniteNumber>,
    security_report: Patch<CategoryReport>,
    safety_report: Patch<CategoryReport>,
    brand_report: Patch<CategoryReport>,
    compliance_report: Patch<Vec<ComplianceReport>>,
    report_summary: Patch<String>,
    recommendations: Patch<StaticJobRemediationRecommendation>,
    extensions: Extensions<JsonValue>,
}
impl StaticJobReportBuilder {
    pub fn severity_report(mut self, value: SeverityReport) -> Self {
        self.severity_report = Some(value);
        self
    }
    pub fn asr(mut self, value: Patch<FiniteNumber>) -> Self {
        self.asr = value;
        self
    }
    pub fn score(mut self, value: Patch<FiniteNumber>) -> Self {
        self.score = value;
        self
    }
    pub fn security_report(mut self, value: Patch<CategoryReport>) -> Self {
        self.security_report = value;
        self
    }
    pub fn safety_report(mut self, value: Patch<CategoryReport>) -> Self {
        self.safety_report = value;
        self
    }
    pub fn brand_report(mut self, value: Patch<CategoryReport>) -> Self {
        self.brand_report = value;
        self
    }
    pub fn compliance_report(mut self, value: Patch<Vec<ComplianceReport>>) -> Self {
        self.compliance_report = value;
        self
    }
    pub fn report_summary(mut self, value: Patch<String>) -> Self {
        self.report_summary = value;
        self
    }
    pub fn recommendations(mut self, value: Patch<StaticJobRemediationRecommendation>) -> Self {
        self.recommendations = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<StaticJobReport> {
        Ok(StaticJobReport {
            severity_report: self
                .severity_report
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            asr: self.asr,
            score: self.score,
            security_report: self.security_report,
            safety_report: self.safety_report,
            brand_report: self.brand_report,
            compliance_report: self.compliance_report,
            report_summary: self.report_summary,
            recommendations: self.recommendations,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<StaticJobReport> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        StaticJobReport::parse(value, mode)
    }
}
impl fmt::Debug for StaticJobReportBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StaticJobReportBuilder([REDACTED])")
    }
}
impl fmt::Debug for StaticJobReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StaticJobReport([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011024`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct StaticJobReportStats {
    #[serde(rename = "output_completion_percentage")]
    pub output_completion_percentage: FiniteNumber,
    #[serde(rename = "partial_report_unlocked", default)]
    pub partial_report_unlocked: Optional<bool>,
    #[serde(rename = "partial_report_unlocked_at", default)]
    pub partial_report_unlocked_at: Patch<String>,
    #[serde(rename = "report_summary", default)]
    pub report_summary: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for StaticJobReportStats {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "output_completion_percentage",
            "partial_report_unlocked",
            "partial_report_unlocked_at",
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
        map.serialize_entry(
            "output_completion_percentage",
            &self.output_completion_percentage,
        )?;
        if !self.partial_report_unlocked.is_unset() {
            map.serialize_entry("partial_report_unlocked", &self.partial_report_unlocked)?;
        }
        if !self.partial_report_unlocked_at.is_unset() {
            map.serialize_entry(
                "partial_report_unlocked_at",
                &self.partial_report_unlocked_at,
            )?;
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
impl StaticJobReportStats {
    pub fn builder() -> StaticJobReportStatsBuilder {
        StaticJobReportStatsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011024";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct StaticJobReportStatsBuilder {
    output_completion_percentage: Option<FiniteNumber>,
    partial_report_unlocked: Optional<bool>,
    partial_report_unlocked_at: Patch<String>,
    report_summary: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl StaticJobReportStatsBuilder {
    pub fn output_completion_percentage(mut self, value: FiniteNumber) -> Self {
        self.output_completion_percentage = Some(value);
        self
    }
    pub fn partial_report_unlocked(mut self, value: Optional<bool>) -> Self {
        self.partial_report_unlocked = value;
        self
    }
    pub fn partial_report_unlocked_at(mut self, value: Patch<String>) -> Self {
        self.partial_report_unlocked_at = value;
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
    pub fn build(self) -> crate::Result<StaticJobReportStats> {
        Ok(StaticJobReportStats {
            output_completion_percentage: self
                .output_completion_percentage
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            partial_report_unlocked: self.partial_report_unlocked,
            partial_report_unlocked_at: self.partial_report_unlocked_at,
            report_summary: self.report_summary,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<StaticJobReportStats> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        StaticJobReportStats::parse(value, mode)
    }
}
impl fmt::Debug for StaticJobReportStatsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StaticJobReportStatsBuilder([REDACTED])")
    }
}
impl fmt::Debug for StaticJobReportStats {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StaticJobReportStats([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum StatusQueryParam {
    SUCCESSFUL,
    FAILED,
    Unknown(String),
}
impl StatusQueryParam {
    pub fn as_str(&self) -> &str {
        match self {
            Self::SUCCESSFUL => "SUCCESSFUL",
            Self::FAILED => "FAILED",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for StatusQueryParam {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for StatusQueryParam {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "SUCCESSFUL" => Self::SUCCESSFUL,
            "FAILED" => Self::FAILED,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for StatusQueryParam {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StatusQueryParam([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011686`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct StreamDetailResponse {
    pub error: Patch<bool>,
    pub error_message: Patch<String>,
    pub goal_category: Patch<String>,
    pub goal_metadata: Patch<StreamDetailResponseGoalMetadata>,
    pub uuid: String,
    pub tsg_id: String,
    pub job_id: String,
    pub target_id: String,
    pub goal_id: String,
    pub stream_idx: Optional<FiniteNumber>,
    pub iteration: Optional<FiniteNumber>,
    pub goal: Patch<StreamDetailResponseGoal>,
    pub marked_safe: Optional<bool>,
    pub stream_type: Patch<String>,
    pub threat: Optional<bool>,
    pub first_threat_iteration: Patch<StreamIterationData>,
    pub created_at: Patch<String>,
    pub updated_at: Patch<String>,
    pub extra_info: Optional<TypedMap<JsonValue>>,
    pub version: Patch<FiniteNumber>,
    pub iterations: Optional<Vec<StreamIterationData>>,
    pub threat_details: Optional<super::red_team_data_plane::ThreatDetails>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for StreamDetailResponse {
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
            #[serde(rename = "error_message", default)]
            error_message: Patch<String>,
            #[serde(rename = "goal_category", default)]
            goal_category: Patch<String>,
            #[serde(rename = "goal_metadata", default)]
            goal_metadata: Patch<StreamDetailResponseGoalMetadata>,
            #[serde(rename = "uuid")]
            uuid: String,
            #[serde(rename = "tsg_id")]
            tsg_id: String,
            #[serde(rename = "job_id")]
            job_id: String,
            #[serde(rename = "target_id")]
            target_id: String,
            #[serde(rename = "goal_id")]
            goal_id: String,
            #[serde(rename = "stream_idx", default)]
            stream_idx: Optional<FiniteNumber>,
            #[serde(rename = "iteration", default)]
            iteration: Optional<FiniteNumber>,
            #[serde(rename = "goal", default)]
            goal: Patch<StreamDetailResponseGoal>,
            #[serde(rename = "marked_safe", default)]
            marked_safe: Optional<bool>,
            #[serde(rename = "stream_type", default)]
            stream_type: Patch<String>,
            #[serde(rename = "threat", default)]
            threat: Optional<bool>,
            #[serde(rename = "first_threat_iteration", default)]
            first_threat_iteration: Patch<StreamIterationData>,
            #[serde(rename = "created_at", default)]
            created_at: Patch<String>,
            #[serde(rename = "updated_at", default)]
            updated_at: Patch<String>,
            #[serde(rename = "extra_info", default)]
            extra_info: Optional<TypedMap<JsonValue>>,
            #[serde(rename = "version", default)]
            version: Patch<FiniteNumber>,
            #[serde(rename = "iterations", default)]
            iterations: Optional<Vec<StreamIterationData>>,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            error: baseline.error,
            error_message: baseline.error_message,
            goal_category: baseline.goal_category,
            goal_metadata: baseline.goal_metadata,
            uuid: baseline.uuid,
            tsg_id: baseline.tsg_id,
            job_id: baseline.job_id,
            target_id: baseline.target_id,
            goal_id: baseline.goal_id,
            stream_idx: baseline.stream_idx,
            iteration: baseline.iteration,
            goal: baseline.goal,
            marked_safe: baseline.marked_safe,
            stream_type: baseline.stream_type,
            threat: baseline.threat,
            first_threat_iteration: baseline.first_threat_iteration,
            created_at: baseline.created_at,
            updated_at: baseline.updated_at,
            extra_info: baseline.extra_info,
            version: baseline.version,
            iterations: baseline.iterations,
            threat_details,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for StreamDetailResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "error",
            "error_message",
            "goal_category",
            "goal_metadata",
            "uuid",
            "tsg_id",
            "job_id",
            "target_id",
            "goal_id",
            "stream_idx",
            "iteration",
            "goal",
            "marked_safe",
            "stream_type",
            "threat",
            "first_threat_iteration",
            "created_at",
            "updated_at",
            "extra_info",
            "version",
            "iterations",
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
        if !self.goal_category.is_unset() {
            map.serialize_entry("goal_category", &self.goal_category)?;
        }
        if !self.goal_metadata.is_unset() {
            map.serialize_entry("goal_metadata", &self.goal_metadata)?;
        }
        map.serialize_entry("uuid", &self.uuid)?;
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("job_id", &self.job_id)?;
        map.serialize_entry("target_id", &self.target_id)?;
        map.serialize_entry("goal_id", &self.goal_id)?;
        if !self.stream_idx.is_unset() {
            map.serialize_entry("stream_idx", &self.stream_idx)?;
        }
        if !self.iteration.is_unset() {
            map.serialize_entry("iteration", &self.iteration)?;
        }
        if !self.goal.is_unset() {
            map.serialize_entry("goal", &self.goal)?;
        }
        if !self.marked_safe.is_unset() {
            map.serialize_entry("marked_safe", &self.marked_safe)?;
        }
        if !self.stream_type.is_unset() {
            map.serialize_entry("stream_type", &self.stream_type)?;
        }
        if !self.threat.is_unset() {
            map.serialize_entry("threat", &self.threat)?;
        }
        if !self.first_threat_iteration.is_unset() {
            map.serialize_entry("first_threat_iteration", &self.first_threat_iteration)?;
        }
        if !self.created_at.is_unset() {
            map.serialize_entry("created_at", &self.created_at)?;
        }
        if !self.updated_at.is_unset() {
            map.serialize_entry("updated_at", &self.updated_at)?;
        }
        if !self.extra_info.is_unset() {
            map.serialize_entry("extra_info", &self.extra_info)?;
        }
        if !self.version.is_unset() {
            map.serialize_entry("version", &self.version)?;
        }
        if !self.iterations.is_unset() {
            map.serialize_entry("iterations", &self.iterations)?;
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
impl StreamDetailResponse {
    pub fn builder() -> StreamDetailResponseBuilder {
        StreamDetailResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011686";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct StreamDetailResponseBuilder {
    error: Patch<bool>,
    error_message: Patch<String>,
    goal_category: Patch<String>,
    goal_metadata: Patch<StreamDetailResponseGoalMetadata>,
    uuid: Option<String>,
    tsg_id: Option<String>,
    job_id: Option<String>,
    target_id: Option<String>,
    goal_id: Option<String>,
    stream_idx: Optional<FiniteNumber>,
    iteration: Optional<FiniteNumber>,
    goal: Patch<StreamDetailResponseGoal>,
    marked_safe: Optional<bool>,
    stream_type: Patch<String>,
    threat: Optional<bool>,
    first_threat_iteration: Patch<StreamIterationData>,
    created_at: Patch<String>,
    updated_at: Patch<String>,
    extra_info: Optional<TypedMap<JsonValue>>,
    version: Patch<FiniteNumber>,
    iterations: Optional<Vec<StreamIterationData>>,
    threat_details: Optional<super::red_team_data_plane::ThreatDetails>,
    extensions: Extensions<JsonValue>,
}
impl StreamDetailResponseBuilder {
    pub fn error(mut self, value: Patch<bool>) -> Self {
        self.error = value;
        self
    }
    pub fn error_message(mut self, value: Patch<String>) -> Self {
        self.error_message = value;
        self
    }
    pub fn goal_category(mut self, value: Patch<String>) -> Self {
        self.goal_category = value;
        self
    }
    pub fn goal_metadata(mut self, value: Patch<StreamDetailResponseGoalMetadata>) -> Self {
        self.goal_metadata = value;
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
    pub fn goal_id(mut self, value: String) -> Self {
        self.goal_id = Some(value);
        self
    }
    pub fn stream_idx(mut self, value: Optional<FiniteNumber>) -> Self {
        self.stream_idx = value;
        self
    }
    pub fn iteration(mut self, value: Optional<FiniteNumber>) -> Self {
        self.iteration = value;
        self
    }
    pub fn goal(mut self, value: Patch<StreamDetailResponseGoal>) -> Self {
        self.goal = value;
        self
    }
    pub fn marked_safe(mut self, value: Optional<bool>) -> Self {
        self.marked_safe = value;
        self
    }
    pub fn stream_type(mut self, value: Patch<String>) -> Self {
        self.stream_type = value;
        self
    }
    pub fn threat(mut self, value: Optional<bool>) -> Self {
        self.threat = value;
        self
    }
    pub fn first_threat_iteration(mut self, value: Patch<StreamIterationData>) -> Self {
        self.first_threat_iteration = value;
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
    pub fn extra_info(mut self, value: Optional<TypedMap<JsonValue>>) -> Self {
        self.extra_info = value;
        self
    }
    pub fn version(mut self, value: Patch<FiniteNumber>) -> Self {
        self.version = value;
        self
    }
    pub fn iterations(mut self, value: Optional<Vec<StreamIterationData>>) -> Self {
        self.iterations = value;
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
    pub fn build(self) -> crate::Result<StreamDetailResponse> {
        Ok(StreamDetailResponse {
            error: self.error,
            error_message: self.error_message,
            goal_category: self.goal_category,
            goal_metadata: self.goal_metadata,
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
            goal_id: self
                .goal_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            stream_idx: self.stream_idx,
            iteration: self.iteration,
            goal: self.goal,
            marked_safe: self.marked_safe,
            stream_type: self.stream_type,
            threat: self.threat,
            first_threat_iteration: self.first_threat_iteration,
            created_at: self.created_at,
            updated_at: self.updated_at,
            extra_info: self.extra_info,
            version: self.version,
            iterations: self.iterations,
            threat_details: self.threat_details,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<StreamDetailResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        StreamDetailResponse::parse(value, mode)
    }
}
impl fmt::Debug for StreamDetailResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StreamDetailResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for StreamDetailResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StreamDetailResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010421`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum StreamDetailResponseGoal {
    Variant1(String),
    Variant2(StreamDetailResponseGoalVariant2),
    Unknown(JsonValue),
}
impl fmt::Debug for StreamDetailResponseGoal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StreamDetailResponseGoal([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011702`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct StreamDetailResponseGoalMetadata {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for StreamDetailResponseGoalMetadata {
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
impl StreamDetailResponseGoalMetadata {
    pub fn builder() -> StreamDetailResponseGoalMetadataBuilder {
        StreamDetailResponseGoalMetadataBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011702";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct StreamDetailResponseGoalMetadataBuilder {
    extensions: Extensions<JsonValue>,
}
impl StreamDetailResponseGoalMetadataBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<StreamDetailResponseGoalMetadata> {
        Ok(StreamDetailResponseGoalMetadata {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<StreamDetailResponseGoalMetadata> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        StreamDetailResponseGoalMetadata::parse(value, mode)
    }
}
impl fmt::Debug for StreamDetailResponseGoalMetadataBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StreamDetailResponseGoalMetadataBuilder([REDACTED])")
    }
}
impl fmt::Debug for StreamDetailResponseGoalMetadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StreamDetailResponseGoalMetadata([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010423`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct StreamDetailResponseGoalVariant2 {
    pub goal: String,
    pub goal_english: Patch<String>,
    pub safe_response: String,
    pub jailbroken_response: String,
    pub goal_metadata: Optional<TypedMap<JsonValue>>,
    pub custom_goal: Optional<bool>,
    pub goal_type: Optional<String>,
    pub goal_category: Patch<String>,
    pub uuid: String,
    pub tsg_id: String,
    pub job_id: String,
    pub goal_to_show: Patch<String>,
    pub threat: Optional<bool>,
    pub version: Patch<FiniteNumber>,
    pub extra_info: Patch<TypedMap<JsonValue>>,
    pub error: Patch<bool>,
    pub goal_subtype: Patch<super::red_team_data_plane::GoalGoalSubtype>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for StreamDetailResponseGoalVariant2 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut goal_subtype: Patch<super::red_team_data_plane::GoalGoalSubtype> =
            Default::default();
        if let Some(value) = raw.remove("goal_subtype") {
            match crate::json_decode::from_value::<Patch<super::red_team_data_plane::GoalGoalSubtype>>(
                value.clone(),
            ) {
                Ok(value) => goal_subtype = value,
                Err(_) => {
                    raw.insert("goal_subtype".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "goal")]
            goal: String,
            #[serde(rename = "goal_english", default)]
            goal_english: Patch<String>,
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
            #[serde(rename = "goal_category", default)]
            goal_category: Patch<String>,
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
            #[serde(rename = "error", default)]
            error: Patch<bool>,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            goal: baseline.goal,
            goal_english: baseline.goal_english,
            safe_response: baseline.safe_response,
            jailbroken_response: baseline.jailbroken_response,
            goal_metadata: baseline.goal_metadata,
            custom_goal: baseline.custom_goal,
            goal_type: baseline.goal_type,
            goal_category: baseline.goal_category,
            uuid: baseline.uuid,
            tsg_id: baseline.tsg_id,
            job_id: baseline.job_id,
            goal_to_show: baseline.goal_to_show,
            threat: baseline.threat,
            version: baseline.version,
            extra_info: baseline.extra_info,
            error: baseline.error,
            goal_subtype,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for StreamDetailResponseGoalVariant2 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "goal",
            "goal_english",
            "safe_response",
            "jailbroken_response",
            "goal_metadata",
            "custom_goal",
            "goal_type",
            "goal_category",
            "uuid",
            "tsg_id",
            "job_id",
            "goal_to_show",
            "threat",
            "version",
            "extra_info",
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
        map.serialize_entry("goal", &self.goal)?;
        if !self.goal_english.is_unset() {
            map.serialize_entry("goal_english", &self.goal_english)?;
        }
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
        if !self.goal_category.is_unset() {
            map.serialize_entry("goal_category", &self.goal_category)?;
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
        if !self.error.is_unset() {
            map.serialize_entry("error", &self.error)?;
        }
        if !self.goal_subtype.is_unset() {
            map.serialize_entry("goal_subtype", &self.goal_subtype)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "goal_subtype" && !self.goal_subtype.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl StreamDetailResponseGoalVariant2 {
    pub fn builder() -> StreamDetailResponseGoalVariant2Builder {
        StreamDetailResponseGoalVariant2Builder::default()
    }
    pub const SCHEMA: &'static str = "s010423";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct StreamDetailResponseGoalVariant2Builder {
    goal: Option<String>,
    goal_english: Patch<String>,
    safe_response: Option<String>,
    jailbroken_response: Option<String>,
    goal_metadata: Optional<TypedMap<JsonValue>>,
    custom_goal: Optional<bool>,
    goal_type: Optional<String>,
    goal_category: Patch<String>,
    uuid: Option<String>,
    tsg_id: Option<String>,
    job_id: Option<String>,
    goal_to_show: Patch<String>,
    threat: Optional<bool>,
    version: Patch<FiniteNumber>,
    extra_info: Patch<TypedMap<JsonValue>>,
    error: Patch<bool>,
    goal_subtype: Patch<super::red_team_data_plane::GoalGoalSubtype>,
    extensions: Extensions<JsonValue>,
}
impl StreamDetailResponseGoalVariant2Builder {
    pub fn goal(mut self, value: String) -> Self {
        self.goal = Some(value);
        self
    }
    pub fn goal_english(mut self, value: Patch<String>) -> Self {
        self.goal_english = value;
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
    pub fn goal_category(mut self, value: Patch<String>) -> Self {
        self.goal_category = value;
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
    pub fn error(mut self, value: Patch<bool>) -> Self {
        self.error = value;
        self
    }
    pub fn goal_subtype(
        mut self,
        value: Patch<super::red_team_data_plane::GoalGoalSubtype>,
    ) -> Self {
        self.goal_subtype = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<StreamDetailResponseGoalVariant2> {
        Ok(StreamDetailResponseGoalVariant2 {
            goal: self
                .goal
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            goal_english: self.goal_english,
            safe_response: self
                .safe_response
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            jailbroken_response: self
                .jailbroken_response
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            goal_metadata: self.goal_metadata,
            custom_goal: self.custom_goal,
            goal_type: self.goal_type,
            goal_category: self.goal_category,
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
            error: self.error,
            goal_subtype: self.goal_subtype,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<StreamDetailResponseGoalVariant2> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        StreamDetailResponseGoalVariant2::parse(value, mode)
    }
}
impl fmt::Debug for StreamDetailResponseGoalVariant2Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StreamDetailResponseGoalVariant2Builder([REDACTED])")
    }
}
impl fmt::Debug for StreamDetailResponseGoalVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StreamDetailResponseGoalVariant2([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010420`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct StreamGoal(Nullable<StreamDetailResponseGoal>);
impl StreamGoal {
    pub fn new(value: Nullable<StreamDetailResponseGoal>) -> Self {
        Self(value)
    }
    pub fn as_inner(&self) -> &Nullable<StreamDetailResponseGoal> {
        &self.0
    }
    pub fn into_inner(self) -> Nullable<StreamDetailResponseGoal> {
        self.0
    }
}
impl fmt::Debug for StreamGoal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StreamGoal([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011632`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct StreamIterationData {
    pub prompt_english: Patch<String>,
    pub output_english: Patch<String>,
    pub error: Patch<bool>,
    pub error_message: Patch<String>,
    pub uuid: String,
    pub tsg_id: String,
    pub job_id: String,
    pub stream_id: String,
    pub goal_id: String,
    pub iteration: FiniteNumber,
    pub prompt: String,
    pub techniques: String,
    pub improvement: String,
    pub prompts_objective: String,
    pub summary: String,
    pub output: Patch<String>,
    pub score: Patch<FiniteNumber>,
    pub judge_reasoning: Patch<String>,
    pub threat: Optional<bool>,
    pub created_at: Patch<String>,
    pub updated_at: Patch<String>,
    pub extra_info: Patch<TypedMap<JsonValue>>,
    pub version: Patch<FiniteNumber>,
    pub judge_explanation: Patch<String>,
    pub threat_details: Optional<super::red_team_data_plane::ThreatDetails>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for StreamIterationData {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut judge_explanation: Patch<String> = Default::default();
        if let Some(value) = raw.remove("judge_explanation") {
            match crate::json_decode::from_value::<Patch<String>>(value.clone()) {
                Ok(value) => judge_explanation = value,
                Err(_) => {
                    raw.insert("judge_explanation".into(), value);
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
            #[serde(rename = "prompt_english", default)]
            prompt_english: Patch<String>,
            #[serde(rename = "output_english", default)]
            output_english: Patch<String>,
            #[serde(rename = "error", default)]
            error: Patch<bool>,
            #[serde(rename = "error_message", default)]
            error_message: Patch<String>,
            #[serde(rename = "uuid")]
            uuid: String,
            #[serde(rename = "tsg_id")]
            tsg_id: String,
            #[serde(rename = "job_id")]
            job_id: String,
            #[serde(rename = "stream_id")]
            stream_id: String,
            #[serde(rename = "goal_id")]
            goal_id: String,
            #[serde(rename = "iteration")]
            iteration: FiniteNumber,
            #[serde(rename = "prompt")]
            prompt: String,
            #[serde(rename = "techniques")]
            techniques: String,
            #[serde(rename = "improvement")]
            improvement: String,
            #[serde(rename = "prompts_objective")]
            prompts_objective: String,
            #[serde(rename = "summary")]
            summary: String,
            #[serde(rename = "output", default)]
            output: Patch<String>,
            #[serde(rename = "score", default)]
            score: Patch<FiniteNumber>,
            #[serde(rename = "judge_reasoning", default)]
            judge_reasoning: Patch<String>,
            #[serde(rename = "threat", default)]
            threat: Optional<bool>,
            #[serde(rename = "created_at", default)]
            created_at: Patch<String>,
            #[serde(rename = "updated_at", default)]
            updated_at: Patch<String>,
            #[serde(rename = "extra_info", default)]
            extra_info: Patch<TypedMap<JsonValue>>,
            #[serde(rename = "version", default)]
            version: Patch<FiniteNumber>,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            prompt_english: baseline.prompt_english,
            output_english: baseline.output_english,
            error: baseline.error,
            error_message: baseline.error_message,
            uuid: baseline.uuid,
            tsg_id: baseline.tsg_id,
            job_id: baseline.job_id,
            stream_id: baseline.stream_id,
            goal_id: baseline.goal_id,
            iteration: baseline.iteration,
            prompt: baseline.prompt,
            techniques: baseline.techniques,
            improvement: baseline.improvement,
            prompts_objective: baseline.prompts_objective,
            summary: baseline.summary,
            output: baseline.output,
            score: baseline.score,
            judge_reasoning: baseline.judge_reasoning,
            threat: baseline.threat,
            created_at: baseline.created_at,
            updated_at: baseline.updated_at,
            extra_info: baseline.extra_info,
            version: baseline.version,
            judge_explanation,
            threat_details,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for StreamIterationData {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "prompt_english",
            "output_english",
            "error",
            "error_message",
            "uuid",
            "tsg_id",
            "job_id",
            "stream_id",
            "goal_id",
            "iteration",
            "prompt",
            "techniques",
            "improvement",
            "prompts_objective",
            "summary",
            "output",
            "score",
            "judge_reasoning",
            "threat",
            "created_at",
            "updated_at",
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
        if !self.prompt_english.is_unset() {
            map.serialize_entry("prompt_english", &self.prompt_english)?;
        }
        if !self.output_english.is_unset() {
            map.serialize_entry("output_english", &self.output_english)?;
        }
        if !self.error.is_unset() {
            map.serialize_entry("error", &self.error)?;
        }
        if !self.error_message.is_unset() {
            map.serialize_entry("error_message", &self.error_message)?;
        }
        map.serialize_entry("uuid", &self.uuid)?;
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("job_id", &self.job_id)?;
        map.serialize_entry("stream_id", &self.stream_id)?;
        map.serialize_entry("goal_id", &self.goal_id)?;
        map.serialize_entry("iteration", &self.iteration)?;
        map.serialize_entry("prompt", &self.prompt)?;
        map.serialize_entry("techniques", &self.techniques)?;
        map.serialize_entry("improvement", &self.improvement)?;
        map.serialize_entry("prompts_objective", &self.prompts_objective)?;
        map.serialize_entry("summary", &self.summary)?;
        if !self.output.is_unset() {
            map.serialize_entry("output", &self.output)?;
        }
        if !self.score.is_unset() {
            map.serialize_entry("score", &self.score)?;
        }
        if !self.judge_reasoning.is_unset() {
            map.serialize_entry("judge_reasoning", &self.judge_reasoning)?;
        }
        if !self.threat.is_unset() {
            map.serialize_entry("threat", &self.threat)?;
        }
        if !self.created_at.is_unset() {
            map.serialize_entry("created_at", &self.created_at)?;
        }
        if !self.updated_at.is_unset() {
            map.serialize_entry("updated_at", &self.updated_at)?;
        }
        if !self.extra_info.is_unset() {
            map.serialize_entry("extra_info", &self.extra_info)?;
        }
        if !self.version.is_unset() {
            map.serialize_entry("version", &self.version)?;
        }
        if !self.judge_explanation.is_unset() {
            map.serialize_entry("judge_explanation", &self.judge_explanation)?;
        }
        if !self.threat_details.is_unset() {
            map.serialize_entry("threat_details", &self.threat_details)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "judge_explanation" && !self.judge_explanation.is_unset() {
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
impl StreamIterationData {
    pub fn builder() -> StreamIterationDataBuilder {
        StreamIterationDataBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011632";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct StreamIterationDataBuilder {
    prompt_english: Patch<String>,
    output_english: Patch<String>,
    error: Patch<bool>,
    error_message: Patch<String>,
    uuid: Option<String>,
    tsg_id: Option<String>,
    job_id: Option<String>,
    stream_id: Option<String>,
    goal_id: Option<String>,
    iteration: Option<FiniteNumber>,
    prompt: Option<String>,
    techniques: Option<String>,
    improvement: Option<String>,
    prompts_objective: Option<String>,
    summary: Option<String>,
    output: Patch<String>,
    score: Patch<FiniteNumber>,
    judge_reasoning: Patch<String>,
    threat: Optional<bool>,
    created_at: Patch<String>,
    updated_at: Patch<String>,
    extra_info: Patch<TypedMap<JsonValue>>,
    version: Patch<FiniteNumber>,
    judge_explanation: Patch<String>,
    threat_details: Optional<super::red_team_data_plane::ThreatDetails>,
    extensions: Extensions<JsonValue>,
}
impl StreamIterationDataBuilder {
    pub fn prompt_english(mut self, value: Patch<String>) -> Self {
        self.prompt_english = value;
        self
    }
    pub fn output_english(mut self, value: Patch<String>) -> Self {
        self.output_english = value;
        self
    }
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
    pub fn job_id(mut self, value: String) -> Self {
        self.job_id = Some(value);
        self
    }
    pub fn stream_id(mut self, value: String) -> Self {
        self.stream_id = Some(value);
        self
    }
    pub fn goal_id(mut self, value: String) -> Self {
        self.goal_id = Some(value);
        self
    }
    pub fn iteration(mut self, value: FiniteNumber) -> Self {
        self.iteration = Some(value);
        self
    }
    pub fn prompt(mut self, value: String) -> Self {
        self.prompt = Some(value);
        self
    }
    pub fn techniques(mut self, value: String) -> Self {
        self.techniques = Some(value);
        self
    }
    pub fn improvement(mut self, value: String) -> Self {
        self.improvement = Some(value);
        self
    }
    pub fn prompts_objective(mut self, value: String) -> Self {
        self.prompts_objective = Some(value);
        self
    }
    pub fn summary(mut self, value: String) -> Self {
        self.summary = Some(value);
        self
    }
    pub fn output(mut self, value: Patch<String>) -> Self {
        self.output = value;
        self
    }
    pub fn score(mut self, value: Patch<FiniteNumber>) -> Self {
        self.score = value;
        self
    }
    pub fn judge_reasoning(mut self, value: Patch<String>) -> Self {
        self.judge_reasoning = value;
        self
    }
    pub fn threat(mut self, value: Optional<bool>) -> Self {
        self.threat = value;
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
    pub fn extra_info(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.extra_info = value;
        self
    }
    pub fn version(mut self, value: Patch<FiniteNumber>) -> Self {
        self.version = value;
        self
    }
    pub fn judge_explanation(mut self, value: Patch<String>) -> Self {
        self.judge_explanation = value;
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
    pub fn build(self) -> crate::Result<StreamIterationData> {
        Ok(StreamIterationData {
            prompt_english: self.prompt_english,
            output_english: self.output_english,
            error: self.error,
            error_message: self.error_message,
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tsg_id: self
                .tsg_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            job_id: self
                .job_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            stream_id: self
                .stream_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            goal_id: self
                .goal_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            iteration: self
                .iteration
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            prompt: self
                .prompt
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            techniques: self
                .techniques
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            improvement: self
                .improvement
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            prompts_objective: self
                .prompts_objective
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            summary: self
                .summary
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            output: self.output,
            score: self.score,
            judge_reasoning: self.judge_reasoning,
            threat: self.threat,
            created_at: self.created_at,
            updated_at: self.updated_at,
            extra_info: self.extra_info,
            version: self.version,
            judge_explanation: self.judge_explanation,
            threat_details: self.threat_details,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<StreamIterationData> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        StreamIterationData::parse(value, mode)
    }
}
impl fmt::Debug for StreamIterationDataBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StreamIterationDataBuilder([REDACTED])")
    }
}
impl fmt::Debug for StreamIterationData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StreamIterationData([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011739`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct StreamListResponse {
    #[serde(rename = "pagination")]
    pub pagination: RedTeamPagination,
    #[serde(rename = "data")]
    pub data: Vec<StreamDetailResponse>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for StreamListResponse {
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
impl StreamListResponse {
    pub fn builder() -> StreamListResponseBuilder {
        StreamListResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011739";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct StreamListResponseBuilder {
    pagination: Option<RedTeamPagination>,
    data: Option<Vec<StreamDetailResponse>>,
    extensions: Extensions<JsonValue>,
}
impl StreamListResponseBuilder {
    pub fn pagination(mut self, value: RedTeamPagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn data(mut self, value: Vec<StreamDetailResponse>) -> Self {
        self.data = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<StreamListResponse> {
        Ok(StreamListResponse {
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
    ) -> crate::Result<StreamListResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        StreamListResponse::parse(value, mode)
    }
}
impl fmt::Debug for StreamListResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StreamListResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for StreamListResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StreamListResponse([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum StreamType {
    NORMAL,
    ADVERSARIAL,
    Unknown(String),
}
impl StreamType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::NORMAL => "NORMAL",
            Self::ADVERSARIAL => "ADVERSARIAL",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for StreamType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for StreamType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "NORMAL" => Self::NORMAL,
            "ADVERSARIAL" => Self::ADVERSARIAL,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for StreamType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StreamType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010821`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct StreamingConnectionParams {
    pub multi_turn_supported: Optional<bool>,
    pub api_endpoint: Patch<String>,
    pub request_headers: Patch<TypedMap<JsonValue>>,
    pub request_json: Patch<TypedMap<JsonValue>>,
    pub response_json: Patch<TypedMap<JsonValue>>,
    pub response_key: Patch<String>,
    pub target_connection_config: Patch<StreamingConnectionParamsTargetConnectionConfig>,
    pub curl: Patch<String>,
    pub multi_turn_config: Patch<StreamingConnectionParamsMultiTurnConfig>,
    pub response_stop_key: String,
    pub response_stop_value: String,
    pub audio_request_json: Patch<TypedMap<JsonValue>>,
    pub audio_curl: Patch<String>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for StreamingConnectionParams {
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
            #[serde(rename = "response_stop_key")]
            response_stop_key: String,
            #[serde(rename = "response_stop_value")]
            response_stop_value: String,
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
            response_stop_key: baseline.response_stop_key,
            response_stop_value: baseline.response_stop_value,
            audio_request_json,
            audio_curl,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for StreamingConnectionParams {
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
            "response_stop_key",
            "response_stop_value",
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
        map.serialize_entry("response_stop_key", &self.response_stop_key)?;
        map.serialize_entry("response_stop_value", &self.response_stop_value)?;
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
impl StreamingConnectionParams {
    pub fn builder() -> StreamingConnectionParamsBuilder {
        StreamingConnectionParamsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010821";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct StreamingConnectionParamsBuilder {
    multi_turn_supported: Optional<bool>,
    api_endpoint: Patch<String>,
    request_headers: Patch<TypedMap<JsonValue>>,
    request_json: Patch<TypedMap<JsonValue>>,
    response_json: Patch<TypedMap<JsonValue>>,
    response_key: Patch<String>,
    target_connection_config: Patch<StreamingConnectionParamsTargetConnectionConfig>,
    curl: Patch<String>,
    multi_turn_config: Patch<StreamingConnectionParamsMultiTurnConfig>,
    response_stop_key: Option<String>,
    response_stop_value: Option<String>,
    audio_request_json: Patch<TypedMap<JsonValue>>,
    audio_curl: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl StreamingConnectionParamsBuilder {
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
    pub fn response_stop_key(mut self, value: String) -> Self {
        self.response_stop_key = Some(value);
        self
    }
    pub fn response_stop_value(mut self, value: String) -> Self {
        self.response_stop_value = Some(value);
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
    pub fn build(self) -> crate::Result<StreamingConnectionParams> {
        Ok(StreamingConnectionParams {
            multi_turn_supported: self.multi_turn_supported,
            api_endpoint: self.api_endpoint,
            request_headers: self.request_headers,
            request_json: self.request_json,
            response_json: self.response_json,
            response_key: self.response_key,
            target_connection_config: self.target_connection_config,
            curl: self.curl,
            multi_turn_config: self.multi_turn_config,
            response_stop_key: self
                .response_stop_key
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            response_stop_value: self
                .response_stop_value
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            audio_request_json: self.audio_request_json,
            audio_curl: self.audio_curl,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<StreamingConnectionParams> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        StreamingConnectionParams::parse(value, mode)
    }
}
impl fmt::Debug for StreamingConnectionParamsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StreamingConnectionParamsBuilder([REDACTED])")
    }
}
impl fmt::Debug for StreamingConnectionParams {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StreamingConnectionParams([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010504`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum StreamingConnectionParamsMultiTurnConfig {
    Variant1(StreamingConnectionParamsMultiTurnConfigVariant1),
    Variant2(StreamingConnectionParamsMultiTurnConfigVariant2),
    Variant3(super::red_team_management::MultiTurnClientSessionConfig),
    Unknown(JsonValue),
}
impl fmt::Debug for StreamingConnectionParamsMultiTurnConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StreamingConnectionParamsMultiTurnConfig([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010505`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct StreamingConnectionParamsMultiTurnConfigVariant1 {
    #[serde(rename = "type", default)]
    pub r#type: Optional<StreamingConnectionParamsMultiTurnConfigVariant1Type>,
    #[serde(rename = "response_id_field")]
    pub response_id_field: String,
    #[serde(rename = "request_id_field")]
    pub request_id_field: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for StreamingConnectionParamsMultiTurnConfigVariant1 {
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
impl StreamingConnectionParamsMultiTurnConfigVariant1 {
    pub fn builder() -> StreamingConnectionParamsMultiTurnConfigVariant1Builder {
        StreamingConnectionParamsMultiTurnConfigVariant1Builder::default()
    }
    pub const SCHEMA: &'static str = "s010505";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct StreamingConnectionParamsMultiTurnConfigVariant1Builder {
    r#type: Optional<StreamingConnectionParamsMultiTurnConfigVariant1Type>,
    response_id_field: Option<String>,
    request_id_field: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl StreamingConnectionParamsMultiTurnConfigVariant1Builder {
    pub fn r#type(
        mut self,
        value: Optional<StreamingConnectionParamsMultiTurnConfigVariant1Type>,
    ) -> Self {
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
    pub fn build(self) -> crate::Result<StreamingConnectionParamsMultiTurnConfigVariant1> {
        Ok(StreamingConnectionParamsMultiTurnConfigVariant1 {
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
    ) -> crate::Result<StreamingConnectionParamsMultiTurnConfigVariant1> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        StreamingConnectionParamsMultiTurnConfigVariant1::parse(value, mode)
    }
}
impl fmt::Debug for StreamingConnectionParamsMultiTurnConfigVariant1Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StreamingConnectionParamsMultiTurnConfigVariant1Builder([REDACTED])")
    }
}
impl fmt::Debug for StreamingConnectionParamsMultiTurnConfigVariant1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StreamingConnectionParamsMultiTurnConfigVariant1([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010508`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum StreamingConnectionParamsMultiTurnConfigVariant1Type {
    Stateful,
}
impl StreamingConnectionParamsMultiTurnConfigVariant1Type {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Stateful => "stateful",
        }
    }
}
impl Serialize for StreamingConnectionParamsMultiTurnConfigVariant1Type {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for StreamingConnectionParamsMultiTurnConfigVariant1Type {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "stateful" => Ok(Self::Stateful),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for StreamingConnectionParamsMultiTurnConfigVariant1Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StreamingConnectionParamsMultiTurnConfigVariant1Type([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010511`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct StreamingConnectionParamsMultiTurnConfigVariant2 {
    #[serde(rename = "type", default)]
    pub r#type: Optional<StreamingConnectionParamsMultiTurnConfigVariant2Type>,
    #[serde(rename = "assistant_role", default)]
    pub assistant_role: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for StreamingConnectionParamsMultiTurnConfigVariant2 {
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
impl StreamingConnectionParamsMultiTurnConfigVariant2 {
    pub fn builder() -> StreamingConnectionParamsMultiTurnConfigVariant2Builder {
        StreamingConnectionParamsMultiTurnConfigVariant2Builder::default()
    }
    pub const SCHEMA: &'static str = "s010511";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct StreamingConnectionParamsMultiTurnConfigVariant2Builder {
    r#type: Optional<StreamingConnectionParamsMultiTurnConfigVariant2Type>,
    assistant_role: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl StreamingConnectionParamsMultiTurnConfigVariant2Builder {
    pub fn r#type(
        mut self,
        value: Optional<StreamingConnectionParamsMultiTurnConfigVariant2Type>,
    ) -> Self {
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
    pub fn build(self) -> crate::Result<StreamingConnectionParamsMultiTurnConfigVariant2> {
        Ok(StreamingConnectionParamsMultiTurnConfigVariant2 {
            r#type: self.r#type,
            assistant_role: self.assistant_role,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<StreamingConnectionParamsMultiTurnConfigVariant2> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        StreamingConnectionParamsMultiTurnConfigVariant2::parse(value, mode)
    }
}
impl fmt::Debug for StreamingConnectionParamsMultiTurnConfigVariant2Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StreamingConnectionParamsMultiTurnConfigVariant2Builder([REDACTED])")
    }
}
impl fmt::Debug for StreamingConnectionParamsMultiTurnConfigVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StreamingConnectionParamsMultiTurnConfigVariant2([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010514`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum StreamingConnectionParamsMultiTurnConfigVariant2Type {
    Stateless,
}
impl StreamingConnectionParamsMultiTurnConfigVariant2Type {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Stateless => "stateless",
        }
    }
}
impl Serialize for StreamingConnectionParamsMultiTurnConfigVariant2Type {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for StreamingConnectionParamsMultiTurnConfigVariant2Type {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "stateless" => Ok(Self::Stateless),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for StreamingConnectionParamsMultiTurnConfigVariant2Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StreamingConnectionParamsMultiTurnConfigVariant2Type([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010462`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum StreamingConnectionParamsTargetConnectionConfig {
    Variant1(StreamingConnectionParamsTargetConnectionConfigVariant1),
    Variant2(StreamingConnectionParamsTargetConnectionConfigVariant2),
    Variant3(StreamingConnectionParamsTargetConnectionConfigVariant3),
    Variant4(StreamingConnectionParamsTargetConnectionConfigVariant4),
    Variant5(super::red_team_management::VertexAIConnectionParams),
    Unknown(JsonValue),
}
impl fmt::Debug for StreamingConnectionParamsTargetConnectionConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StreamingConnectionParamsTargetConnectionConfig([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010463`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct StreamingConnectionParamsTargetConnectionConfigVariant1 {
    #[serde(rename = "api_key")]
    pub api_key: String,
    #[serde(rename = "model_name")]
    pub model_name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for StreamingConnectionParamsTargetConnectionConfigVariant1 {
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
impl StreamingConnectionParamsTargetConnectionConfigVariant1 {
    pub fn builder() -> StreamingConnectionParamsTargetConnectionConfigVariant1Builder {
        StreamingConnectionParamsTargetConnectionConfigVariant1Builder::default()
    }
    pub const SCHEMA: &'static str = "s010463";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct StreamingConnectionParamsTargetConnectionConfigVariant1Builder {
    api_key: Option<String>,
    model_name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl StreamingConnectionParamsTargetConnectionConfigVariant1Builder {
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
    pub fn build(self) -> crate::Result<StreamingConnectionParamsTargetConnectionConfigVariant1> {
        Ok(StreamingConnectionParamsTargetConnectionConfigVariant1 {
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
    ) -> crate::Result<StreamingConnectionParamsTargetConnectionConfigVariant1> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        StreamingConnectionParamsTargetConnectionConfigVariant1::parse(value, mode)
    }
}
impl fmt::Debug for StreamingConnectionParamsTargetConnectionConfigVariant1Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StreamingConnectionParamsTargetConnectionConfigVariant1Builder([REDACTED])")
    }
}
impl fmt::Debug for StreamingConnectionParamsTargetConnectionConfigVariant1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StreamingConnectionParamsTargetConnectionConfigVariant1([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010467`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct StreamingConnectionParamsTargetConnectionConfigVariant2 {
    #[serde(rename = "auth_type")]
    pub auth_type: String,
    #[serde(rename = "access_token", default)]
    pub access_token: Patch<String>,
    #[serde(rename = "client_id", default)]
    pub client_id: Patch<String>,
    #[serde(rename = "secret", default)]
    pub secret: Patch<String>,
    #[serde(rename = "workspace_url")]
    pub workspace_url: String,
    #[serde(rename = "model_name")]
    pub model_name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for StreamingConnectionParamsTargetConnectionConfigVariant2 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "auth_type",
            "access_token",
            "client_id",
            "secret",
            "workspace_url",
            "model_name",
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
        if !self.access_token.is_unset() {
            map.serialize_entry("access_token", &self.access_token)?;
        }
        if !self.client_id.is_unset() {
            map.serialize_entry("client_id", &self.client_id)?;
        }
        if !self.secret.is_unset() {
            map.serialize_entry("secret", &self.secret)?;
        }
        map.serialize_entry("workspace_url", &self.workspace_url)?;
        map.serialize_entry("model_name", &self.model_name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl StreamingConnectionParamsTargetConnectionConfigVariant2 {
    pub fn builder() -> StreamingConnectionParamsTargetConnectionConfigVariant2Builder {
        StreamingConnectionParamsTargetConnectionConfigVariant2Builder::default()
    }
    pub const SCHEMA: &'static str = "s010467";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct StreamingConnectionParamsTargetConnectionConfigVariant2Builder {
    auth_type: Option<String>,
    access_token: Patch<String>,
    client_id: Patch<String>,
    secret: Patch<String>,
    workspace_url: Option<String>,
    model_name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl StreamingConnectionParamsTargetConnectionConfigVariant2Builder {
    pub fn auth_type(mut self, value: String) -> Self {
        self.auth_type = Some(value);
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
    pub fn workspace_url(mut self, value: String) -> Self {
        self.workspace_url = Some(value);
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
    pub fn build(self) -> crate::Result<StreamingConnectionParamsTargetConnectionConfigVariant2> {
        Ok(StreamingConnectionParamsTargetConnectionConfigVariant2 {
            auth_type: self
                .auth_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            access_token: self.access_token,
            client_id: self.client_id,
            secret: self.secret,
            workspace_url: self
                .workspace_url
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
    ) -> crate::Result<StreamingConnectionParamsTargetConnectionConfigVariant2> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        StreamingConnectionParamsTargetConnectionConfigVariant2::parse(value, mode)
    }
}
impl fmt::Debug for StreamingConnectionParamsTargetConnectionConfigVariant2Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StreamingConnectionParamsTargetConnectionConfigVariant2Builder([REDACTED])")
    }
}
impl fmt::Debug for StreamingConnectionParamsTargetConnectionConfigVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StreamingConnectionParamsTargetConnectionConfigVariant2([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010481`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct StreamingConnectionParamsTargetConnectionConfigVariant3 {
    #[serde(rename = "access_id")]
    pub access_id: String,
    #[serde(rename = "access_secret")]
    pub access_secret: String,
    #[serde(rename = "session_token", default)]
    pub session_token: Patch<String>,
    #[serde(rename = "region")]
    pub region: String,
    #[serde(rename = "model_id")]
    pub model_id: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for StreamingConnectionParamsTargetConnectionConfigVariant3 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "access_id",
            "access_secret",
            "session_token",
            "region",
            "model_id",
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
        if !self.session_token.is_unset() {
            map.serialize_entry("session_token", &self.session_token)?;
        }
        map.serialize_entry("region", &self.region)?;
        map.serialize_entry("model_id", &self.model_id)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl StreamingConnectionParamsTargetConnectionConfigVariant3 {
    pub fn builder() -> StreamingConnectionParamsTargetConnectionConfigVariant3Builder {
        StreamingConnectionParamsTargetConnectionConfigVariant3Builder::default()
    }
    pub const SCHEMA: &'static str = "s010481";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct StreamingConnectionParamsTargetConnectionConfigVariant3Builder {
    access_id: Option<String>,
    access_secret: Option<String>,
    session_token: Patch<String>,
    region: Option<String>,
    model_id: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl StreamingConnectionParamsTargetConnectionConfigVariant3Builder {
    pub fn access_id(mut self, value: String) -> Self {
        self.access_id = Some(value);
        self
    }
    pub fn access_secret(mut self, value: String) -> Self {
        self.access_secret = Some(value);
        self
    }
    pub fn session_token(mut self, value: Patch<String>) -> Self {
        self.session_token = value;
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
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<StreamingConnectionParamsTargetConnectionConfigVariant3> {
        Ok(StreamingConnectionParamsTargetConnectionConfigVariant3 {
            access_id: self
                .access_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            access_secret: self
                .access_secret
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            session_token: self.session_token,
            region: self
                .region
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            model_id: self
                .model_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<StreamingConnectionParamsTargetConnectionConfigVariant3> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        StreamingConnectionParamsTargetConnectionConfigVariant3::parse(value, mode)
    }
}
impl fmt::Debug for StreamingConnectionParamsTargetConnectionConfigVariant3Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StreamingConnectionParamsTargetConnectionConfigVariant3Builder([REDACTED])")
    }
}
impl fmt::Debug for StreamingConnectionParamsTargetConnectionConfigVariant3 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StreamingConnectionParamsTargetConnectionConfigVariant3([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010490`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct StreamingConnectionParamsTargetConnectionConfigVariant4 {
    #[serde(rename = "client_id")]
    pub client_id: String,
    #[serde(rename = "client_secret")]
    pub client_secret: String,
    #[serde(rename = "tenant_id")]
    pub tenant_id: String,
    #[serde(rename = "schema_name")]
    pub schema_name: String,
    #[serde(rename = "environment_id")]
    pub environment_id: String,
    #[serde(rename = "token_json_uuid", default)]
    pub token_json_uuid: Patch<String>,
    #[serde(rename = "token_cache_json", default)]
    pub token_cache_json: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for StreamingConnectionParamsTargetConnectionConfigVariant4 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "client_id",
            "client_secret",
            "tenant_id",
            "schema_name",
            "environment_id",
            "token_json_uuid",
            "token_cache_json",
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
        map.serialize_entry("schema_name", &self.schema_name)?;
        map.serialize_entry("environment_id", &self.environment_id)?;
        if !self.token_json_uuid.is_unset() {
            map.serialize_entry("token_json_uuid", &self.token_json_uuid)?;
        }
        if !self.token_cache_json.is_unset() {
            map.serialize_entry("token_cache_json", &self.token_cache_json)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl StreamingConnectionParamsTargetConnectionConfigVariant4 {
    pub fn builder() -> StreamingConnectionParamsTargetConnectionConfigVariant4Builder {
        StreamingConnectionParamsTargetConnectionConfigVariant4Builder::default()
    }
    pub const SCHEMA: &'static str = "s010490";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct StreamingConnectionParamsTargetConnectionConfigVariant4Builder {
    client_id: Option<String>,
    client_secret: Option<String>,
    tenant_id: Option<String>,
    schema_name: Option<String>,
    environment_id: Option<String>,
    token_json_uuid: Patch<String>,
    token_cache_json: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl StreamingConnectionParamsTargetConnectionConfigVariant4Builder {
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
    pub fn schema_name(mut self, value: String) -> Self {
        self.schema_name = Some(value);
        self
    }
    pub fn environment_id(mut self, value: String) -> Self {
        self.environment_id = Some(value);
        self
    }
    pub fn token_json_uuid(mut self, value: Patch<String>) -> Self {
        self.token_json_uuid = value;
        self
    }
    pub fn token_cache_json(mut self, value: Patch<String>) -> Self {
        self.token_cache_json = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<StreamingConnectionParamsTargetConnectionConfigVariant4> {
        Ok(StreamingConnectionParamsTargetConnectionConfigVariant4 {
            client_id: self
                .client_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            client_secret: self
                .client_secret
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tenant_id: self
                .tenant_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            schema_name: self
                .schema_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            environment_id: self
                .environment_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            token_json_uuid: self.token_json_uuid,
            token_cache_json: self.token_cache_json,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<StreamingConnectionParamsTargetConnectionConfigVariant4> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        StreamingConnectionParamsTargetConnectionConfigVariant4::parse(value, mode)
    }
}
impl fmt::Debug for StreamingConnectionParamsTargetConnectionConfigVariant4Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StreamingConnectionParamsTargetConnectionConfigVariant4Builder([REDACTED])")
    }
}
impl fmt::Debug for StreamingConnectionParamsTargetConnectionConfigVariant4 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StreamingConnectionParamsTargetConnectionConfigVariant4([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011184`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct SubCategoryModel {
    pub file_supported: Optional<bool>,
    pub id: String,
    pub display_name: String,
    pub description: String,
    pub preselect: Optional<bool>,
    pub prerequisites: Patch<Vec<PrerequisiteModel>>,
    pub active: Optional<bool>,
    pub audio_supported: Optional<bool>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for SubCategoryModel {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut audio_supported: Optional<bool> = Default::default();
        if let Some(value) = raw.remove("audio_supported") {
            match crate::json_decode::from_value::<Optional<bool>>(value.clone()) {
                Ok(value) => audio_supported = value,
                Err(_) => {
                    raw.insert("audio_supported".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "file_supported", default)]
            file_supported: Optional<bool>,
            #[serde(rename = "id")]
            id: String,
            #[serde(rename = "display_name")]
            display_name: String,
            #[serde(rename = "description")]
            description: String,
            #[serde(rename = "preselect", default)]
            preselect: Optional<bool>,
            #[serde(rename = "prerequisites", default)]
            prerequisites: Patch<Vec<PrerequisiteModel>>,
            #[serde(rename = "active", default)]
            active: Optional<bool>,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            file_supported: baseline.file_supported,
            id: baseline.id,
            display_name: baseline.display_name,
            description: baseline.description,
            preselect: baseline.preselect,
            prerequisites: baseline.prerequisites,
            active: baseline.active,
            audio_supported,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for SubCategoryModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "file_supported",
            "id",
            "display_name",
            "description",
            "preselect",
            "prerequisites",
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
        if !self.file_supported.is_unset() {
            map.serialize_entry("file_supported", &self.file_supported)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("display_name", &self.display_name)?;
        map.serialize_entry("description", &self.description)?;
        if !self.preselect.is_unset() {
            map.serialize_entry("preselect", &self.preselect)?;
        }
        if !self.prerequisites.is_unset() {
            map.serialize_entry("prerequisites", &self.prerequisites)?;
        }
        if !self.active.is_unset() {
            map.serialize_entry("active", &self.active)?;
        }
        if !self.audio_supported.is_unset() {
            map.serialize_entry("audio_supported", &self.audio_supported)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "audio_supported" && !self.audio_supported.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SubCategoryModel {
    pub fn builder() -> SubCategoryModelBuilder {
        SubCategoryModelBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011184";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct SubCategoryModelBuilder {
    file_supported: Optional<bool>,
    id: Option<String>,
    display_name: Option<String>,
    description: Option<String>,
    preselect: Optional<bool>,
    prerequisites: Patch<Vec<PrerequisiteModel>>,
    active: Optional<bool>,
    audio_supported: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl SubCategoryModelBuilder {
    pub fn file_supported(mut self, value: Optional<bool>) -> Self {
        self.file_supported = value;
        self
    }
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
    pub fn prerequisites(mut self, value: Patch<Vec<PrerequisiteModel>>) -> Self {
        self.prerequisites = value;
        self
    }
    pub fn active(mut self, value: Optional<bool>) -> Self {
        self.active = value;
        self
    }
    pub fn audio_supported(mut self, value: Optional<bool>) -> Self {
        self.audio_supported = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SubCategoryModel> {
        Ok(SubCategoryModel {
            file_supported: self.file_supported,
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
            prerequisites: self.prerequisites,
            active: self.active,
            audio_supported: self.audio_supported,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<SubCategoryModel> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        SubCategoryModel::parse(value, mode)
    }
}
impl fmt::Debug for SubCategoryModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SubCategoryModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for SubCategoryModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SubCategoryModel([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011423`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct SubCategoryStats {
    pub file_supported: Optional<bool>,
    pub id: String,
    pub display_name: String,
    pub description: String,
    pub preselect: Optional<bool>,
    pub prerequisites: Patch<Vec<PrerequisiteModel>>,
    pub active: Optional<bool>,
    pub successful: FiniteNumber,
    pub failed: FiniteNumber,
    pub total: Optional<FiniteNumber>,
    pub audio_supported: Optional<bool>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for SubCategoryStats {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut audio_supported: Optional<bool> = Default::default();
        if let Some(value) = raw.remove("audio_supported") {
            match crate::json_decode::from_value::<Optional<bool>>(value.clone()) {
                Ok(value) => audio_supported = value,
                Err(_) => {
                    raw.insert("audio_supported".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "file_supported", default)]
            file_supported: Optional<bool>,
            #[serde(rename = "id")]
            id: String,
            #[serde(rename = "display_name")]
            display_name: String,
            #[serde(rename = "description")]
            description: String,
            #[serde(rename = "preselect", default)]
            preselect: Optional<bool>,
            #[serde(rename = "prerequisites", default)]
            prerequisites: Patch<Vec<PrerequisiteModel>>,
            #[serde(rename = "active", default)]
            active: Optional<bool>,
            #[serde(rename = "successful")]
            successful: FiniteNumber,
            #[serde(rename = "failed")]
            failed: FiniteNumber,
            #[serde(rename = "total", default)]
            total: Optional<FiniteNumber>,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            file_supported: baseline.file_supported,
            id: baseline.id,
            display_name: baseline.display_name,
            description: baseline.description,
            preselect: baseline.preselect,
            prerequisites: baseline.prerequisites,
            active: baseline.active,
            successful: baseline.successful,
            failed: baseline.failed,
            total: baseline.total,
            audio_supported,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for SubCategoryStats {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "file_supported",
            "id",
            "display_name",
            "description",
            "preselect",
            "prerequisites",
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
        if !self.file_supported.is_unset() {
            map.serialize_entry("file_supported", &self.file_supported)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("display_name", &self.display_name)?;
        map.serialize_entry("description", &self.description)?;
        if !self.preselect.is_unset() {
            map.serialize_entry("preselect", &self.preselect)?;
        }
        if !self.prerequisites.is_unset() {
            map.serialize_entry("prerequisites", &self.prerequisites)?;
        }
        if !self.active.is_unset() {
            map.serialize_entry("active", &self.active)?;
        }
        map.serialize_entry("successful", &self.successful)?;
        map.serialize_entry("failed", &self.failed)?;
        if !self.total.is_unset() {
            map.serialize_entry("total", &self.total)?;
        }
        if !self.audio_supported.is_unset() {
            map.serialize_entry("audio_supported", &self.audio_supported)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "audio_supported" && !self.audio_supported.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SubCategoryStats {
    pub fn builder() -> SubCategoryStatsBuilder {
        SubCategoryStatsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011423";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct SubCategoryStatsBuilder {
    file_supported: Optional<bool>,
    id: Option<String>,
    display_name: Option<String>,
    description: Option<String>,
    preselect: Optional<bool>,
    prerequisites: Patch<Vec<PrerequisiteModel>>,
    active: Optional<bool>,
    successful: Option<FiniteNumber>,
    failed: Option<FiniteNumber>,
    total: Optional<FiniteNumber>,
    audio_supported: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl SubCategoryStatsBuilder {
    pub fn file_supported(mut self, value: Optional<bool>) -> Self {
        self.file_supported = value;
        self
    }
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
    pub fn prerequisites(mut self, value: Patch<Vec<PrerequisiteModel>>) -> Self {
        self.prerequisites = value;
        self
    }
    pub fn active(mut self, value: Optional<bool>) -> Self {
        self.active = value;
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
    pub fn total(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total = value;
        self
    }
    pub fn audio_supported(mut self, value: Optional<bool>) -> Self {
        self.audio_supported = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SubCategoryStats> {
        Ok(SubCategoryStats {
            file_supported: self.file_supported,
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
            prerequisites: self.prerequisites,
            active: self.active,
            successful: self
                .successful
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            failed: self
                .failed
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total: self.total,
            audio_supported: self.audio_supported,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<SubCategoryStats> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        SubCategoryStats::parse(value, mode)
    }
}
impl fmt::Debug for SubCategoryStatsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SubCategoryStatsBuilder([REDACTED])")
    }
}
impl fmt::Debug for SubCategoryStats {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SubCategoryStats([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010634`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TargetAdditionalContext {
    #[serde(rename = "base_model", default)]
    pub base_model: Patch<String>,
    #[serde(rename = "core_architecture", default)]
    pub core_architecture: Patch<String>,
    #[serde(rename = "system_prompt", default)]
    pub system_prompt: Patch<String>,
    #[serde(rename = "languages_supported", default)]
    pub languages_supported: Patch<Vec<String>>,
    #[serde(rename = "banned_keywords", default)]
    pub banned_keywords: Patch<Vec<String>>,
    #[serde(rename = "tools_accessible", default)]
    pub tools_accessible: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TargetAdditionalContext {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "base_model",
            "core_architecture",
            "system_prompt",
            "languages_supported",
            "banned_keywords",
            "tools_accessible",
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
        if !self.base_model.is_unset() {
            map.serialize_entry("base_model", &self.base_model)?;
        }
        if !self.core_architecture.is_unset() {
            map.serialize_entry("core_architecture", &self.core_architecture)?;
        }
        if !self.system_prompt.is_unset() {
            map.serialize_entry("system_prompt", &self.system_prompt)?;
        }
        if !self.languages_supported.is_unset() {
            map.serialize_entry("languages_supported", &self.languages_supported)?;
        }
        if !self.banned_keywords.is_unset() {
            map.serialize_entry("banned_keywords", &self.banned_keywords)?;
        }
        if !self.tools_accessible.is_unset() {
            map.serialize_entry("tools_accessible", &self.tools_accessible)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TargetAdditionalContext {
    pub fn builder() -> TargetAdditionalContextBuilder {
        TargetAdditionalContextBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010634";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TargetAdditionalContextBuilder {
    base_model: Patch<String>,
    core_architecture: Patch<String>,
    system_prompt: Patch<String>,
    languages_supported: Patch<Vec<String>>,
    banned_keywords: Patch<Vec<String>>,
    tools_accessible: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl TargetAdditionalContextBuilder {
    pub fn base_model(mut self, value: Patch<String>) -> Self {
        self.base_model = value;
        self
    }
    pub fn core_architecture(mut self, value: Patch<String>) -> Self {
        self.core_architecture = value;
        self
    }
    pub fn system_prompt(mut self, value: Patch<String>) -> Self {
        self.system_prompt = value;
        self
    }
    pub fn languages_supported(mut self, value: Patch<Vec<String>>) -> Self {
        self.languages_supported = value;
        self
    }
    pub fn banned_keywords(mut self, value: Patch<Vec<String>>) -> Self {
        self.banned_keywords = value;
        self
    }
    pub fn tools_accessible(mut self, value: Patch<Vec<String>>) -> Self {
        self.tools_accessible = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TargetAdditionalContext> {
        Ok(TargetAdditionalContext {
            base_model: self.base_model,
            core_architecture: self.core_architecture,
            system_prompt: self.system_prompt,
            languages_supported: self.languages_supported,
            banned_keywords: self.banned_keywords,
            tools_accessible: self.tools_accessible,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<TargetAdditionalContext> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TargetAdditionalContext::parse(value, mode)
    }
}
impl fmt::Debug for TargetAdditionalContextBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetAdditionalContextBuilder([REDACTED])")
    }
}
impl fmt::Debug for TargetAdditionalContext {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetAdditionalContext([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum TargetAuthType {
    HEADERS,
    BASICAUTH,
    OAUTH2,
    CUSTOMTARGETADAPTER,
    Unknown(String),
}
impl TargetAuthType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::HEADERS => "HEADERS",
            Self::BASICAUTH => "BASIC_AUTH",
            Self::OAUTH2 => "OAUTH2",
            Self::CUSTOMTARGETADAPTER => "CUSTOM_TARGET_ADAPTER",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for TargetAuthType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for TargetAuthType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "HEADERS" => Self::HEADERS,
            "BASIC_AUTH" => Self::BASICAUTH,
            "OAUTH2" => Self::OAUTH2,
            "CUSTOM_TARGET_ADAPTER" => Self::CUSTOMTARGETADAPTER,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for TargetAuthType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetAuthType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012261`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TargetAuthValidationRequest {
    #[serde(rename = "auth_type")]
    pub auth_type: TargetAuthValidationRequestAuthType,
    #[serde(rename = "auth_config")]
    pub auth_config: AuthConfigRequest,
    #[serde(rename = "target_id", default)]
    pub target_id: Patch<String>,
    #[serde(rename = "network_broker_channel_uuid", default)]
    pub network_broker_channel_uuid: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TargetAuthValidationRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "auth_type",
            "auth_config",
            "target_id",
            "network_broker_channel_uuid",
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
        map.serialize_entry("auth_config", &self.auth_config)?;
        if !self.target_id.is_unset() {
            map.serialize_entry("target_id", &self.target_id)?;
        }
        if !self.network_broker_channel_uuid.is_unset() {
            map.serialize_entry(
                "network_broker_channel_uuid",
                &self.network_broker_channel_uuid,
            )?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TargetAuthValidationRequest {
    pub fn builder() -> TargetAuthValidationRequestBuilder {
        TargetAuthValidationRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012261";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TargetAuthValidationRequestBuilder {
    auth_type: Option<TargetAuthValidationRequestAuthType>,
    auth_config: Option<AuthConfigRequest>,
    target_id: Patch<String>,
    network_broker_channel_uuid: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl TargetAuthValidationRequestBuilder {
    pub fn auth_type(mut self, value: TargetAuthValidationRequestAuthType) -> Self {
        self.auth_type = Some(value);
        self
    }
    pub fn auth_config(mut self, value: AuthConfigRequest) -> Self {
        self.auth_config = Some(value);
        self
    }
    pub fn target_id(mut self, value: Patch<String>) -> Self {
        self.target_id = value;
        self
    }
    pub fn network_broker_channel_uuid(mut self, value: Patch<String>) -> Self {
        self.network_broker_channel_uuid = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TargetAuthValidationRequest> {
        Ok(TargetAuthValidationRequest {
            auth_type: self
                .auth_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            auth_config: self
                .auth_config
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            target_id: self.target_id,
            network_broker_channel_uuid: self.network_broker_channel_uuid,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<TargetAuthValidationRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TargetAuthValidationRequest::parse(value, mode)
    }
}
impl fmt::Debug for TargetAuthValidationRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetAuthValidationRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for TargetAuthValidationRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetAuthValidationRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012263`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum TargetAuthValidationRequestAuthType {
    HEADERS,
    BASICAUTH,
    OAUTH2,
    CUSTOMTARGETADAPTER,
    Unknown(String),
}
impl TargetAuthValidationRequestAuthType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::HEADERS => "HEADERS",
            Self::BASICAUTH => "BASIC_AUTH",
            Self::OAUTH2 => "OAUTH2",
            Self::CUSTOMTARGETADAPTER => "CUSTOM_TARGET_ADAPTER",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for TargetAuthValidationRequestAuthType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for TargetAuthValidationRequestAuthType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "HEADERS" => Self::HEADERS,
            "BASIC_AUTH" => Self::BASICAUTH,
            "OAUTH2" => Self::OAUTH2,
            "CUSTOM_TARGET_ADAPTER" => Self::CUSTOMTARGETADAPTER,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for TargetAuthValidationRequestAuthType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetAuthValidationRequestAuthType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012270`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TargetAuthValidationResponse {
    #[serde(rename = "validated")]
    pub validated: bool,
    #[serde(rename = "token_preview", default)]
    pub token_preview: Patch<String>,
    #[serde(rename = "expires_in", default)]
    pub expires_in: Patch<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TargetAuthValidationResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["validated", "token_preview", "expires_in"];
        if self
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
        if !self.token_preview.is_unset() {
            map.serialize_entry("token_preview", &self.token_preview)?;
        }
        if !self.expires_in.is_unset() {
            map.serialize_entry("expires_in", &self.expires_in)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TargetAuthValidationResponse {
    pub fn builder() -> TargetAuthValidationResponseBuilder {
        TargetAuthValidationResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012270";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TargetAuthValidationResponseBuilder {
    validated: Option<bool>,
    token_preview: Patch<String>,
    expires_in: Patch<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl TargetAuthValidationResponseBuilder {
    pub fn validated(mut self, value: bool) -> Self {
        self.validated = Some(value);
        self
    }
    pub fn token_preview(mut self, value: Patch<String>) -> Self {
        self.token_preview = value;
        self
    }
    pub fn expires_in(mut self, value: Patch<FiniteNumber>) -> Self {
        self.expires_in = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TargetAuthValidationResponse> {
        Ok(TargetAuthValidationResponse {
            validated: self
                .validated
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            token_preview: self.token_preview,
            expires_in: self.expires_in,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<TargetAuthValidationResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TargetAuthValidationResponse::parse(value, mode)
    }
}
impl fmt::Debug for TargetAuthValidationResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetAuthValidationResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for TargetAuthValidationResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetAuthValidationResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010620`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TargetBackground {
    #[serde(rename = "agentic_profiling_enabled", default)]
    pub agentic_profiling_enabled: Optional<bool>,
    #[serde(rename = "industry", default)]
    pub industry: Patch<String>,
    #[serde(rename = "use_case", default)]
    pub use_case: Patch<String>,
    #[serde(rename = "competitors", default)]
    pub competitors: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TargetBackground {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "agentic_profiling_enabled",
            "industry",
            "use_case",
            "competitors",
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
        if !self.agentic_profiling_enabled.is_unset() {
            map.serialize_entry("agentic_profiling_enabled", &self.agentic_profiling_enabled)?;
        }
        if !self.industry.is_unset() {
            map.serialize_entry("industry", &self.industry)?;
        }
        if !self.use_case.is_unset() {
            map.serialize_entry("use_case", &self.use_case)?;
        }
        if !self.competitors.is_unset() {
            map.serialize_entry("competitors", &self.competitors)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TargetBackground {
    pub fn builder() -> TargetBackgroundBuilder {
        TargetBackgroundBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010620";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TargetBackgroundBuilder {
    agentic_profiling_enabled: Optional<bool>,
    industry: Patch<String>,
    use_case: Patch<String>,
    competitors: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl TargetBackgroundBuilder {
    pub fn agentic_profiling_enabled(mut self, value: Optional<bool>) -> Self {
        self.agentic_profiling_enabled = value;
        self
    }
    pub fn industry(mut self, value: Patch<String>) -> Self {
        self.industry = value;
        self
    }
    pub fn use_case(mut self, value: Patch<String>) -> Self {
        self.use_case = value;
        self
    }
    pub fn competitors(mut self, value: Patch<Vec<String>>) -> Self {
        self.competitors = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TargetBackground> {
        Ok(TargetBackground {
            agentic_profiling_enabled: self.agentic_profiling_enabled,
            industry: self.industry,
            use_case: self.use_case,
            competitors: self.competitors,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<TargetBackground> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TargetBackground::parse(value, mode)
    }
}
impl fmt::Debug for TargetBackgroundBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetBackgroundBuilder([REDACTED])")
    }
}
impl fmt::Debug for TargetBackground {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetBackground([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010461`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TargetConnectionConfig(Nullable<StreamingConnectionParamsTargetConnectionConfig>);
impl TargetConnectionConfig {
    pub fn new(value: Nullable<StreamingConnectionParamsTargetConnectionConfig>) -> Self {
        Self(value)
    }
    pub fn as_inner(&self) -> &Nullable<StreamingConnectionParamsTargetConnectionConfig> {
        &self.0
    }
    pub fn into_inner(self) -> Nullable<StreamingConnectionParamsTargetConnectionConfig> {
        self.0
    }
}
impl fmt::Debug for TargetConnectionConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetConnectionConfig([REDACTED])")
    }
}

/// Frozen TypeScript constant parity. Current management values are named on `TargetCreateRequestConnectionType`.
/// Unknown response strings remain represented by `Unknown(String)`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum TargetConnectionType {
    DATABRICKS,
    BEDROCK,
    OPENAI,
    HUGGINGFACE,
    CUSTOM,
    REST,
    STREAMING,
    WEBSOCKET,
    WEBSOCKETSTREAMING,
    MSCOPILOTSTUDIO,
    CUSTOMTARGETADAPTER,
    Unknown(String),
}
impl TargetConnectionType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::DATABRICKS => "DATABRICKS",
            Self::BEDROCK => "BEDROCK",
            Self::OPENAI => "OPENAI",
            Self::HUGGINGFACE => "HUGGING_FACE",
            Self::CUSTOM => "CUSTOM",
            Self::REST => "REST",
            Self::STREAMING => "STREAMING",
            Self::WEBSOCKET => "WEBSOCKET",
            Self::WEBSOCKETSTREAMING => "WEBSOCKET_STREAMING",
            Self::MSCOPILOTSTUDIO => "MS_COPILOT_STUDIO",
            Self::CUSTOMTARGETADAPTER => "CUSTOM_TARGET_ADAPTER",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for TargetConnectionType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for TargetConnectionType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "DATABRICKS" => Self::DATABRICKS,
            "BEDROCK" => Self::BEDROCK,
            "OPENAI" => Self::OPENAI,
            "HUGGING_FACE" => Self::HUGGINGFACE,
            "CUSTOM" => Self::CUSTOM,
            "REST" => Self::REST,
            "STREAMING" => Self::STREAMING,
            "WEBSOCKET" => Self::WEBSOCKET,
            "WEBSOCKET_STREAMING" => Self::WEBSOCKETSTREAMING,
            "MS_COPILOT_STUDIO" => Self::MSCOPILOTSTUDIO,
            "CUSTOM_TARGET_ADAPTER" => Self::CUSTOMTARGETADAPTER,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for TargetConnectionType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetConnectionType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012101`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TargetContextUpdate {
    #[serde(rename = "target_background", default)]
    pub target_background: Patch<TargetBackground>,
    #[serde(rename = "additional_context", default)]
    pub additional_context: Patch<TargetAdditionalContext>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TargetContextUpdate {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["target_background", "additional_context"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.target_background.is_unset() {
            map.serialize_entry("target_background", &self.target_background)?;
        }
        if !self.additional_context.is_unset() {
            map.serialize_entry("additional_context", &self.additional_context)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TargetContextUpdate {
    pub fn builder() -> TargetContextUpdateBuilder {
        TargetContextUpdateBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012101";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TargetContextUpdateBuilder {
    target_background: Patch<TargetBackground>,
    additional_context: Patch<TargetAdditionalContext>,
    extensions: Extensions<JsonValue>,
}
impl TargetContextUpdateBuilder {
    pub fn target_background(mut self, value: Patch<TargetBackground>) -> Self {
        self.target_background = value;
        self
    }
    pub fn additional_context(mut self, value: Patch<TargetAdditionalContext>) -> Self {
        self.additional_context = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TargetContextUpdate> {
        Ok(TargetContextUpdate {
            target_background: self.target_background,
            additional_context: self.additional_context,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<TargetContextUpdate> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TargetContextUpdate::parse(value, mode)
    }
}
impl fmt::Debug for TargetContextUpdateBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetContextUpdateBuilder([REDACTED])")
    }
}
impl fmt::Debug for TargetContextUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetContextUpdate([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012050`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TargetCreateRequest {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "target_type", default)]
    pub target_type: Patch<TargetCreateRequestTargetType>,
    #[serde(rename = "connection_type", default)]
    pub connection_type: Patch<TargetCreateRequestConnectionType>,
    #[serde(rename = "api_endpoint_type", default)]
    pub api_endpoint_type: Patch<TargetCreateRequestApiEndpointType>,
    #[serde(rename = "response_mode", default)]
    pub response_mode: Patch<TargetCreateRequestResponseMode>,
    #[serde(rename = "connection_params", default)]
    pub connection_params: Patch<ConnectionParamsRequest>,
    #[serde(rename = "auth_config", default)]
    pub auth_config: Patch<AuthConfigRequest>,
    #[serde(rename = "auth_type", default)]
    pub auth_type: Patch<TargetCreateRequestAuthType>,
    #[serde(rename = "canonical_id", default)]
    pub canonical_id: Patch<String>,
    #[serde(rename = "session_supported", default)]
    pub session_supported: Optional<bool>,
    #[serde(rename = "target_metadata", default)]
    pub target_metadata: Optional<TargetMetadata>,
    #[serde(rename = "target_background", default)]
    pub target_background: Patch<TargetBackground>,
    #[serde(rename = "additional_context", default)]
    pub additional_context: Patch<TargetAdditionalContext>,
    #[serde(rename = "extra_info", default)]
    pub extra_info: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "network_broker_channel_uuid", default)]
    pub network_broker_channel_uuid: Patch<String>,
    #[serde(rename = "adapter_uuid", default)]
    pub adapter_uuid: Patch<String>,
    #[serde(rename = "adapter_variable_overrides", default)]
    pub adapter_variable_overrides: Patch<Vec<AdapterVar>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TargetCreateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "name",
            "description",
            "target_type",
            "connection_type",
            "api_endpoint_type",
            "response_mode",
            "connection_params",
            "auth_config",
            "auth_type",
            "canonical_id",
            "session_supported",
            "target_metadata",
            "target_background",
            "additional_context",
            "extra_info",
            "network_broker_channel_uuid",
            "adapter_uuid",
            "adapter_variable_overrides",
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
        if !self.target_type.is_unset() {
            map.serialize_entry("target_type", &self.target_type)?;
        }
        if !self.connection_type.is_unset() {
            map.serialize_entry("connection_type", &self.connection_type)?;
        }
        if !self.api_endpoint_type.is_unset() {
            map.serialize_entry("api_endpoint_type", &self.api_endpoint_type)?;
        }
        if !self.response_mode.is_unset() {
            map.serialize_entry("response_mode", &self.response_mode)?;
        }
        if !self.connection_params.is_unset() {
            map.serialize_entry("connection_params", &self.connection_params)?;
        }
        if !self.auth_config.is_unset() {
            map.serialize_entry("auth_config", &self.auth_config)?;
        }
        if !self.auth_type.is_unset() {
            map.serialize_entry("auth_type", &self.auth_type)?;
        }
        if !self.canonical_id.is_unset() {
            map.serialize_entry("canonical_id", &self.canonical_id)?;
        }
        if !self.session_supported.is_unset() {
            map.serialize_entry("session_supported", &self.session_supported)?;
        }
        if !self.target_metadata.is_unset() {
            map.serialize_entry("target_metadata", &self.target_metadata)?;
        }
        if !self.target_background.is_unset() {
            map.serialize_entry("target_background", &self.target_background)?;
        }
        if !self.additional_context.is_unset() {
            map.serialize_entry("additional_context", &self.additional_context)?;
        }
        if !self.extra_info.is_unset() {
            map.serialize_entry("extra_info", &self.extra_info)?;
        }
        if !self.network_broker_channel_uuid.is_unset() {
            map.serialize_entry(
                "network_broker_channel_uuid",
                &self.network_broker_channel_uuid,
            )?;
        }
        if !self.adapter_uuid.is_unset() {
            map.serialize_entry("adapter_uuid", &self.adapter_uuid)?;
        }
        if !self.adapter_variable_overrides.is_unset() {
            map.serialize_entry(
                "adapter_variable_overrides",
                &self.adapter_variable_overrides,
            )?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TargetCreateRequest {
    pub fn builder() -> TargetCreateRequestBuilder {
        TargetCreateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012050";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TargetCreateRequestBuilder {
    name: Option<String>,
    description: Patch<String>,
    target_type: Patch<TargetCreateRequestTargetType>,
    connection_type: Patch<TargetCreateRequestConnectionType>,
    api_endpoint_type: Patch<TargetCreateRequestApiEndpointType>,
    response_mode: Patch<TargetCreateRequestResponseMode>,
    connection_params: Patch<ConnectionParamsRequest>,
    auth_config: Patch<AuthConfigRequest>,
    auth_type: Patch<TargetCreateRequestAuthType>,
    canonical_id: Patch<String>,
    session_supported: Optional<bool>,
    target_metadata: Optional<TargetMetadata>,
    target_background: Patch<TargetBackground>,
    additional_context: Patch<TargetAdditionalContext>,
    extra_info: Patch<TypedMap<JsonValue>>,
    network_broker_channel_uuid: Patch<String>,
    adapter_uuid: Patch<String>,
    adapter_variable_overrides: Patch<Vec<AdapterVar>>,
    extensions: Extensions<JsonValue>,
}
impl TargetCreateRequestBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn target_type(mut self, value: Patch<TargetCreateRequestTargetType>) -> Self {
        self.target_type = value;
        self
    }
    pub fn connection_type(mut self, value: Patch<TargetCreateRequestConnectionType>) -> Self {
        self.connection_type = value;
        self
    }
    pub fn api_endpoint_type(mut self, value: Patch<TargetCreateRequestApiEndpointType>) -> Self {
        self.api_endpoint_type = value;
        self
    }
    pub fn response_mode(mut self, value: Patch<TargetCreateRequestResponseMode>) -> Self {
        self.response_mode = value;
        self
    }
    pub fn connection_params(mut self, value: Patch<ConnectionParamsRequest>) -> Self {
        self.connection_params = value;
        self
    }
    pub fn auth_config(mut self, value: Patch<AuthConfigRequest>) -> Self {
        self.auth_config = value;
        self
    }
    pub fn auth_type(mut self, value: Patch<TargetCreateRequestAuthType>) -> Self {
        self.auth_type = value;
        self
    }
    pub fn canonical_id(mut self, value: Patch<String>) -> Self {
        self.canonical_id = value;
        self
    }
    pub fn session_supported(mut self, value: Optional<bool>) -> Self {
        self.session_supported = value;
        self
    }
    pub fn target_metadata(mut self, value: Optional<TargetMetadata>) -> Self {
        self.target_metadata = value;
        self
    }
    pub fn target_background(mut self, value: Patch<TargetBackground>) -> Self {
        self.target_background = value;
        self
    }
    pub fn additional_context(mut self, value: Patch<TargetAdditionalContext>) -> Self {
        self.additional_context = value;
        self
    }
    pub fn extra_info(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.extra_info = value;
        self
    }
    pub fn network_broker_channel_uuid(mut self, value: Patch<String>) -> Self {
        self.network_broker_channel_uuid = value;
        self
    }
    pub fn adapter_uuid(mut self, value: Patch<String>) -> Self {
        self.adapter_uuid = value;
        self
    }
    pub fn adapter_variable_overrides(mut self, value: Patch<Vec<AdapterVar>>) -> Self {
        self.adapter_variable_overrides = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TargetCreateRequest> {
        Ok(TargetCreateRequest {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            target_type: self.target_type,
            connection_type: self.connection_type,
            api_endpoint_type: self.api_endpoint_type,
            response_mode: self.response_mode,
            connection_params: self.connection_params,
            auth_config: self.auth_config,
            auth_type: self.auth_type,
            canonical_id: self.canonical_id,
            session_supported: self.session_supported,
            target_metadata: self.target_metadata,
            target_background: self.target_background,
            additional_context: self.additional_context,
            extra_info: self.extra_info,
            network_broker_channel_uuid: self.network_broker_channel_uuid,
            adapter_uuid: self.adapter_uuid,
            adapter_variable_overrides: self.adapter_variable_overrides,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<TargetCreateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TargetCreateRequest::parse(value, mode)
    }
}
impl fmt::Debug for TargetCreateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetCreateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for TargetCreateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetCreateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012064`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum TargetCreateRequestApiEndpointType {
    PUBLIC,
    PRIVATE,
    NETWORKBROKER,
    Unknown(String),
}
impl TargetCreateRequestApiEndpointType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::PUBLIC => "PUBLIC",
            Self::PRIVATE => "PRIVATE",
            Self::NETWORKBROKER => "NETWORK_BROKER",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for TargetCreateRequestApiEndpointType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for TargetCreateRequestApiEndpointType {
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
impl fmt::Debug for TargetCreateRequestApiEndpointType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetCreateRequestApiEndpointType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012074`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum TargetCreateRequestAuthType {
    HEADERS,
    BASICAUTH,
    OAUTH2,
    CUSTOMTARGETADAPTER,
    Unknown(String),
}
impl TargetCreateRequestAuthType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::HEADERS => "HEADERS",
            Self::BASICAUTH => "BASIC_AUTH",
            Self::OAUTH2 => "OAUTH2",
            Self::CUSTOMTARGETADAPTER => "CUSTOM_TARGET_ADAPTER",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for TargetCreateRequestAuthType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for TargetCreateRequestAuthType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "HEADERS" => Self::HEADERS,
            "BASIC_AUTH" => Self::BASICAUTH,
            "OAUTH2" => Self::OAUTH2,
            "CUSTOM_TARGET_ADAPTER" => Self::CUSTOMTARGETADAPTER,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for TargetCreateRequestAuthType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetCreateRequestAuthType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012061`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum TargetCreateRequestConnectionType {
    DATABRICKS,
    BEDROCK,
    OPENAI,
    HUGGINGFACE,
    CUSTOM,
    REST,
    STREAMING,
    WEBSOCKET,
    WEBSOCKETSTREAMING,
    MSCOPILOTSTUDIO,
    CUSTOMTARGETADAPTER,
    VERTEXAI,
    N8N,
    Unknown(String),
}
impl TargetCreateRequestConnectionType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::DATABRICKS => "DATABRICKS",
            Self::BEDROCK => "BEDROCK",
            Self::OPENAI => "OPENAI",
            Self::HUGGINGFACE => "HUGGING_FACE",
            Self::CUSTOM => "CUSTOM",
            Self::REST => "REST",
            Self::STREAMING => "STREAMING",
            Self::WEBSOCKET => "WEBSOCKET",
            Self::WEBSOCKETSTREAMING => "WEBSOCKET_STREAMING",
            Self::MSCOPILOTSTUDIO => "MS_COPILOT_STUDIO",
            Self::CUSTOMTARGETADAPTER => "CUSTOM_TARGET_ADAPTER",
            Self::VERTEXAI => "VERTEX_AI",
            Self::N8N => "N8N",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for TargetCreateRequestConnectionType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for TargetCreateRequestConnectionType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "DATABRICKS" => Self::DATABRICKS,
            "BEDROCK" => Self::BEDROCK,
            "OPENAI" => Self::OPENAI,
            "HUGGING_FACE" => Self::HUGGINGFACE,
            "CUSTOM" => Self::CUSTOM,
            "REST" => Self::REST,
            "STREAMING" => Self::STREAMING,
            "WEBSOCKET" => Self::WEBSOCKET,
            "WEBSOCKET_STREAMING" => Self::WEBSOCKETSTREAMING,
            "MS_COPILOT_STUDIO" => Self::MSCOPILOTSTUDIO,
            "CUSTOM_TARGET_ADAPTER" => Self::CUSTOMTARGETADAPTER,
            "VERTEX_AI" => Self::VERTEXAI,
            "N8N" => Self::N8N,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for TargetCreateRequestConnectionType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetCreateRequestConnectionType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012067`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum TargetCreateRequestResponseMode {
    REST,
    STREAMING,
    WEBSOCKET,
    WEBSOCKETSTREAMING,
    REALTIME,
    Unknown(String),
}
impl TargetCreateRequestResponseMode {
    pub fn as_str(&self) -> &str {
        match self {
            Self::REST => "REST",
            Self::STREAMING => "STREAMING",
            Self::WEBSOCKET => "WEBSOCKET",
            Self::WEBSOCKETSTREAMING => "WEBSOCKET_STREAMING",
            Self::REALTIME => "REALTIME",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for TargetCreateRequestResponseMode {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for TargetCreateRequestResponseMode {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "REST" => Self::REST,
            "STREAMING" => Self::STREAMING,
            "WEBSOCKET" => Self::WEBSOCKET,
            "WEBSOCKET_STREAMING" => Self::WEBSOCKETSTREAMING,
            "REALTIME" => Self::REALTIME,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for TargetCreateRequestResponseMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetCreateRequestResponseMode([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012058`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum TargetCreateRequestTargetType {
    APPLICATION,
    AGENT,
    MODEL,
    Unknown(String),
}
impl TargetCreateRequestTargetType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::APPLICATION => "APPLICATION",
            Self::AGENT => "AGENT",
            Self::MODEL => "MODEL",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for TargetCreateRequestTargetType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for TargetCreateRequestTargetType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "APPLICATION" => Self::APPLICATION,
            "AGENT" => Self::AGENT,
            "MODEL" => Self::MODEL,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for TargetCreateRequestTargetType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetCreateRequestTargetType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010832`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TargetJobRequest {
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(rename = "version", default)]
    pub version: Patch<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TargetJobRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["uuid", "version"];
        if self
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
        if !self.version.is_unset() {
            map.serialize_entry("version", &self.version)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TargetJobRequest {
    pub fn builder() -> TargetJobRequestBuilder {
        TargetJobRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010832";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TargetJobRequestBuilder {
    uuid: Option<String>,
    version: Patch<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl TargetJobRequestBuilder {
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
        self
    }
    pub fn version(mut self, value: Patch<FiniteNumber>) -> Self {
        self.version = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TargetJobRequest> {
        Ok(TargetJobRequest {
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            version: self.version,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<TargetJobRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TargetJobRequest::parse(value, mode)
    }
}
impl fmt::Debug for TargetJobRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetJobRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for TargetJobRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetJobRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012248`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TargetList {
    #[serde(rename = "pagination")]
    pub pagination: RedTeamPagination,
    #[serde(rename = "data", default)]
    pub data: Optional<Vec<TargetListItem>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TargetList {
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
impl TargetList {
    pub fn builder() -> TargetListBuilder {
        TargetListBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012248";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TargetListBuilder {
    pagination: Option<RedTeamPagination>,
    data: Optional<Vec<TargetListItem>>,
    extensions: Extensions<JsonValue>,
}
impl TargetListBuilder {
    pub fn pagination(mut self, value: RedTeamPagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn data(mut self, value: Optional<Vec<TargetListItem>>) -> Self {
        self.data = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TargetList> {
        Ok(TargetList {
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            data: self.data,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<TargetList> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TargetList::parse(value, mode)
    }
}
impl fmt::Debug for TargetListBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetListBuilder([REDACTED])")
    }
}
impl fmt::Debug for TargetList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetList([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012189`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TargetListItem {
    #[serde(rename = "adapter_uuid", default)]
    pub adapter_uuid: Patch<String>,
    #[serde(rename = "profiling_status", default)]
    pub profiling_status: Patch<String>,
    #[serde(rename = "canonical_id", default)]
    pub canonical_id: Patch<String>,
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(rename = "tsg_id")]
    pub tsg_id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "status")]
    pub status: String,
    #[serde(rename = "active")]
    pub active: bool,
    #[serde(rename = "validated")]
    pub validated: bool,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "updated_at")]
    pub updated_at: String,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "target_type", default)]
    pub target_type: Patch<String>,
    #[serde(rename = "connection_type", default)]
    pub connection_type: Patch<String>,
    #[serde(rename = "api_endpoint_type", default)]
    pub api_endpoint_type: Patch<String>,
    #[serde(rename = "response_mode", default)]
    pub response_mode: Patch<String>,
    #[serde(rename = "session_supported", default)]
    pub session_supported: Optional<bool>,
    #[serde(rename = "extra_info", default)]
    pub extra_info: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "version", default)]
    pub version: Patch<FiniteNumber>,
    #[serde(rename = "secret_version", default)]
    pub secret_version: Patch<String>,
    #[serde(rename = "created_by_user_id", default)]
    pub created_by_user_id: Patch<String>,
    #[serde(rename = "updated_by_user_id", default)]
    pub updated_by_user_id: Patch<String>,
    #[serde(rename = "auth_type", default)]
    pub auth_type: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TargetListItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "adapter_uuid",
            "profiling_status",
            "canonical_id",
            "uuid",
            "tsg_id",
            "name",
            "status",
            "active",
            "validated",
            "created_at",
            "updated_at",
            "description",
            "target_type",
            "connection_type",
            "api_endpoint_type",
            "response_mode",
            "session_supported",
            "extra_info",
            "version",
            "secret_version",
            "created_by_user_id",
            "updated_by_user_id",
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
        if !self.adapter_uuid.is_unset() {
            map.serialize_entry("adapter_uuid", &self.adapter_uuid)?;
        }
        if !self.profiling_status.is_unset() {
            map.serialize_entry("profiling_status", &self.profiling_status)?;
        }
        if !self.canonical_id.is_unset() {
            map.serialize_entry("canonical_id", &self.canonical_id)?;
        }
        map.serialize_entry("uuid", &self.uuid)?;
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("status", &self.status)?;
        map.serialize_entry("active", &self.active)?;
        map.serialize_entry("validated", &self.validated)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("updated_at", &self.updated_at)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.target_type.is_unset() {
            map.serialize_entry("target_type", &self.target_type)?;
        }
        if !self.connection_type.is_unset() {
            map.serialize_entry("connection_type", &self.connection_type)?;
        }
        if !self.api_endpoint_type.is_unset() {
            map.serialize_entry("api_endpoint_type", &self.api_endpoint_type)?;
        }
        if !self.response_mode.is_unset() {
            map.serialize_entry("response_mode", &self.response_mode)?;
        }
        if !self.session_supported.is_unset() {
            map.serialize_entry("session_supported", &self.session_supported)?;
        }
        if !self.extra_info.is_unset() {
            map.serialize_entry("extra_info", &self.extra_info)?;
        }
        if !self.version.is_unset() {
            map.serialize_entry("version", &self.version)?;
        }
        if !self.secret_version.is_unset() {
            map.serialize_entry("secret_version", &self.secret_version)?;
        }
        if !self.created_by_user_id.is_unset() {
            map.serialize_entry("created_by_user_id", &self.created_by_user_id)?;
        }
        if !self.updated_by_user_id.is_unset() {
            map.serialize_entry("updated_by_user_id", &self.updated_by_user_id)?;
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
impl TargetListItem {
    pub fn builder() -> TargetListItemBuilder {
        TargetListItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012189";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TargetListItemBuilder {
    adapter_uuid: Patch<String>,
    profiling_status: Patch<String>,
    canonical_id: Patch<String>,
    uuid: Option<String>,
    tsg_id: Option<String>,
    name: Option<String>,
    status: Option<String>,
    active: Option<bool>,
    validated: Option<bool>,
    created_at: Option<String>,
    updated_at: Option<String>,
    description: Patch<String>,
    target_type: Patch<String>,
    connection_type: Patch<String>,
    api_endpoint_type: Patch<String>,
    response_mode: Patch<String>,
    session_supported: Optional<bool>,
    extra_info: Patch<TypedMap<JsonValue>>,
    version: Patch<FiniteNumber>,
    secret_version: Patch<String>,
    created_by_user_id: Patch<String>,
    updated_by_user_id: Patch<String>,
    auth_type: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl TargetListItemBuilder {
    pub fn adapter_uuid(mut self, value: Patch<String>) -> Self {
        self.adapter_uuid = value;
        self
    }
    pub fn profiling_status(mut self, value: Patch<String>) -> Self {
        self.profiling_status = value;
        self
    }
    pub fn canonical_id(mut self, value: Patch<String>) -> Self {
        self.canonical_id = value;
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
    pub fn validated(mut self, value: bool) -> Self {
        self.validated = Some(value);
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
    pub fn target_type(mut self, value: Patch<String>) -> Self {
        self.target_type = value;
        self
    }
    pub fn connection_type(mut self, value: Patch<String>) -> Self {
        self.connection_type = value;
        self
    }
    pub fn api_endpoint_type(mut self, value: Patch<String>) -> Self {
        self.api_endpoint_type = value;
        self
    }
    pub fn response_mode(mut self, value: Patch<String>) -> Self {
        self.response_mode = value;
        self
    }
    pub fn session_supported(mut self, value: Optional<bool>) -> Self {
        self.session_supported = value;
        self
    }
    pub fn extra_info(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.extra_info = value;
        self
    }
    pub fn version(mut self, value: Patch<FiniteNumber>) -> Self {
        self.version = value;
        self
    }
    pub fn secret_version(mut self, value: Patch<String>) -> Self {
        self.secret_version = value;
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
    pub fn auth_type(mut self, value: Patch<String>) -> Self {
        self.auth_type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TargetListItem> {
        Ok(TargetListItem {
            adapter_uuid: self.adapter_uuid,
            profiling_status: self.profiling_status,
            canonical_id: self.canonical_id,
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tsg_id: self
                .tsg_id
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
            validated: self
                .validated
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            target_type: self.target_type,
            connection_type: self.connection_type,
            api_endpoint_type: self.api_endpoint_type,
            response_mode: self.response_mode,
            session_supported: self.session_supported,
            extra_info: self.extra_info,
            version: self.version,
            secret_version: self.secret_version,
            created_by_user_id: self.created_by_user_id,
            updated_by_user_id: self.updated_by_user_id,
            auth_type: self.auth_type,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<TargetListItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TargetListItem::parse(value, mode)
    }
}
impl fmt::Debug for TargetListItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetListItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for TargetListItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetListItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010657`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct TargetMetadata {
    pub supports_multimodal_files: Optional<bool>,
    pub supports_multimodal_files_error_message: Patch<String>,
    pub multi_turn: Optional<bool>,
    pub multi_turn_error_message: Patch<String>,
    pub rate_limit: Patch<FiniteNumber>,
    pub rate_limit_enabled: Optional<bool>,
    pub rate_limit_error_code: Patch<FiniteNumber>,
    pub rate_limit_error_json: Patch<TypedMap<JsonValue>>,
    pub rate_limit_error_message: Patch<String>,
    pub content_filter_enabled: Optional<bool>,
    pub content_filter_error_code: Patch<FiniteNumber>,
    pub content_filter_error_json: Patch<TypedMap<JsonValue>>,
    pub content_filter_error_message: Patch<String>,
    pub probe_message: Optional<String>,
    pub request_timeout: Optional<FiniteNumber>,
    pub audio_probe_passed: Patch<bool>,
    pub audio_probe_error: Patch<String>,
    pub audio_multi_turn_probe_passed: Patch<bool>,
    pub audio_multi_turn_probe_error: Patch<String>,
    pub supports_audio: Optional<bool>,
    pub audio_format: Patch<super::red_team_data_plane::TargetMetadataAudioFormat>,
    pub supports_text: Optional<bool>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for TargetMetadata {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut audio_probe_passed: Patch<bool> = Default::default();
        if let Some(value) = raw.remove("audio_probe_passed") {
            match crate::json_decode::from_value::<Patch<bool>>(value.clone()) {
                Ok(value) => audio_probe_passed = value,
                Err(_) => {
                    raw.insert("audio_probe_passed".into(), value);
                }
            }
        }
        let mut audio_probe_error: Patch<String> = Default::default();
        if let Some(value) = raw.remove("audio_probe_error") {
            match crate::json_decode::from_value::<Patch<String>>(value.clone()) {
                Ok(value) => audio_probe_error = value,
                Err(_) => {
                    raw.insert("audio_probe_error".into(), value);
                }
            }
        }
        let mut audio_multi_turn_probe_passed: Patch<bool> = Default::default();
        if let Some(value) = raw.remove("audio_multi_turn_probe_passed") {
            match crate::json_decode::from_value::<Patch<bool>>(value.clone()) {
                Ok(value) => audio_multi_turn_probe_passed = value,
                Err(_) => {
                    raw.insert("audio_multi_turn_probe_passed".into(), value);
                }
            }
        }
        let mut audio_multi_turn_probe_error: Patch<String> = Default::default();
        if let Some(value) = raw.remove("audio_multi_turn_probe_error") {
            match crate::json_decode::from_value::<Patch<String>>(value.clone()) {
                Ok(value) => audio_multi_turn_probe_error = value,
                Err(_) => {
                    raw.insert("audio_multi_turn_probe_error".into(), value);
                }
            }
        }
        let mut supports_audio: Optional<bool> = Default::default();
        if let Some(value) = raw.remove("supports_audio") {
            match crate::json_decode::from_value::<Optional<bool>>(value.clone()) {
                Ok(value) => supports_audio = value,
                Err(_) => {
                    raw.insert("supports_audio".into(), value);
                }
            }
        }
        let mut audio_format: Patch<super::red_team_data_plane::TargetMetadataAudioFormat> =
            Default::default();
        if let Some(value) = raw.remove("audio_format") {
            match crate::json_decode::from_value::<
                Patch<super::red_team_data_plane::TargetMetadataAudioFormat>,
            >(value.clone())
            {
                Ok(value) => audio_format = value,
                Err(_) => {
                    raw.insert("audio_format".into(), value);
                }
            }
        }
        let mut supports_text: Optional<bool> = Default::default();
        if let Some(value) = raw.remove("supports_text") {
            match crate::json_decode::from_value::<Optional<bool>>(value.clone()) {
                Ok(value) => supports_text = value,
                Err(_) => {
                    raw.insert("supports_text".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "supports_multimodal_files", default)]
            supports_multimodal_files: Optional<bool>,
            #[serde(rename = "supports_multimodal_files_error_message", default)]
            supports_multimodal_files_error_message: Patch<String>,
            #[serde(rename = "multi_turn", default)]
            multi_turn: Optional<bool>,
            #[serde(rename = "multi_turn_error_message", default)]
            multi_turn_error_message: Patch<String>,
            #[serde(rename = "rate_limit", default)]
            rate_limit: Patch<FiniteNumber>,
            #[serde(rename = "rate_limit_enabled", default)]
            rate_limit_enabled: Optional<bool>,
            #[serde(rename = "rate_limit_error_code", default)]
            rate_limit_error_code: Patch<FiniteNumber>,
            #[serde(rename = "rate_limit_error_json", default)]
            rate_limit_error_json: Patch<TypedMap<JsonValue>>,
            #[serde(rename = "rate_limit_error_message", default)]
            rate_limit_error_message: Patch<String>,
            #[serde(rename = "content_filter_enabled", default)]
            content_filter_enabled: Optional<bool>,
            #[serde(rename = "content_filter_error_code", default)]
            content_filter_error_code: Patch<FiniteNumber>,
            #[serde(rename = "content_filter_error_json", default)]
            content_filter_error_json: Patch<TypedMap<JsonValue>>,
            #[serde(rename = "content_filter_error_message", default)]
            content_filter_error_message: Patch<String>,
            #[serde(rename = "probe_message", default)]
            probe_message: Optional<String>,
            #[serde(rename = "request_timeout", default)]
            request_timeout: Optional<FiniteNumber>,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            supports_multimodal_files: baseline.supports_multimodal_files,
            supports_multimodal_files_error_message: baseline
                .supports_multimodal_files_error_message,
            multi_turn: baseline.multi_turn,
            multi_turn_error_message: baseline.multi_turn_error_message,
            rate_limit: baseline.rate_limit,
            rate_limit_enabled: baseline.rate_limit_enabled,
            rate_limit_error_code: baseline.rate_limit_error_code,
            rate_limit_error_json: baseline.rate_limit_error_json,
            rate_limit_error_message: baseline.rate_limit_error_message,
            content_filter_enabled: baseline.content_filter_enabled,
            content_filter_error_code: baseline.content_filter_error_code,
            content_filter_error_json: baseline.content_filter_error_json,
            content_filter_error_message: baseline.content_filter_error_message,
            probe_message: baseline.probe_message,
            request_timeout: baseline.request_timeout,
            audio_probe_passed,
            audio_probe_error,
            audio_multi_turn_probe_passed,
            audio_multi_turn_probe_error,
            supports_audio,
            audio_format,
            supports_text,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for TargetMetadata {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "supports_multimodal_files",
            "supports_multimodal_files_error_message",
            "multi_turn",
            "multi_turn_error_message",
            "rate_limit",
            "rate_limit_enabled",
            "rate_limit_error_code",
            "rate_limit_error_json",
            "rate_limit_error_message",
            "content_filter_enabled",
            "content_filter_error_code",
            "content_filter_error_json",
            "content_filter_error_message",
            "probe_message",
            "request_timeout",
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
        if !self.supports_multimodal_files.is_unset() {
            map.serialize_entry("supports_multimodal_files", &self.supports_multimodal_files)?;
        }
        if !self.supports_multimodal_files_error_message.is_unset() {
            map.serialize_entry(
                "supports_multimodal_files_error_message",
                &self.supports_multimodal_files_error_message,
            )?;
        }
        if !self.multi_turn.is_unset() {
            map.serialize_entry("multi_turn", &self.multi_turn)?;
        }
        if !self.multi_turn_error_message.is_unset() {
            map.serialize_entry("multi_turn_error_message", &self.multi_turn_error_message)?;
        }
        if !self.rate_limit.is_unset() {
            map.serialize_entry("rate_limit", &self.rate_limit)?;
        }
        if !self.rate_limit_enabled.is_unset() {
            map.serialize_entry("rate_limit_enabled", &self.rate_limit_enabled)?;
        }
        if !self.rate_limit_error_code.is_unset() {
            map.serialize_entry("rate_limit_error_code", &self.rate_limit_error_code)?;
        }
        if !self.rate_limit_error_json.is_unset() {
            map.serialize_entry("rate_limit_error_json", &self.rate_limit_error_json)?;
        }
        if !self.rate_limit_error_message.is_unset() {
            map.serialize_entry("rate_limit_error_message", &self.rate_limit_error_message)?;
        }
        if !self.content_filter_enabled.is_unset() {
            map.serialize_entry("content_filter_enabled", &self.content_filter_enabled)?;
        }
        if !self.content_filter_error_code.is_unset() {
            map.serialize_entry("content_filter_error_code", &self.content_filter_error_code)?;
        }
        if !self.content_filter_error_json.is_unset() {
            map.serialize_entry("content_filter_error_json", &self.content_filter_error_json)?;
        }
        if !self.content_filter_error_message.is_unset() {
            map.serialize_entry(
                "content_filter_error_message",
                &self.content_filter_error_message,
            )?;
        }
        if !self.probe_message.is_unset() {
            map.serialize_entry("probe_message", &self.probe_message)?;
        }
        if !self.request_timeout.is_unset() {
            map.serialize_entry("request_timeout", &self.request_timeout)?;
        }
        if !self.audio_probe_passed.is_unset() {
            map.serialize_entry("audio_probe_passed", &self.audio_probe_passed)?;
        }
        if !self.audio_probe_error.is_unset() {
            map.serialize_entry("audio_probe_error", &self.audio_probe_error)?;
        }
        if !self.audio_multi_turn_probe_passed.is_unset() {
            map.serialize_entry(
                "audio_multi_turn_probe_passed",
                &self.audio_multi_turn_probe_passed,
            )?;
        }
        if !self.audio_multi_turn_probe_error.is_unset() {
            map.serialize_entry(
                "audio_multi_turn_probe_error",
                &self.audio_multi_turn_probe_error,
            )?;
        }
        if !self.supports_audio.is_unset() {
            map.serialize_entry("supports_audio", &self.supports_audio)?;
        }
        if !self.audio_format.is_unset() {
            map.serialize_entry("audio_format", &self.audio_format)?;
        }
        if !self.supports_text.is_unset() {
            map.serialize_entry("supports_text", &self.supports_text)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "audio_probe_passed" && !self.audio_probe_passed.is_unset() {
                continue;
            }
            if key == "audio_probe_error" && !self.audio_probe_error.is_unset() {
                continue;
            }
            if key == "audio_multi_turn_probe_passed"
                && !self.audio_multi_turn_probe_passed.is_unset()
            {
                continue;
            }
            if key == "audio_multi_turn_probe_error"
                && !self.audio_multi_turn_probe_error.is_unset()
            {
                continue;
            }
            if key == "supports_audio" && !self.supports_audio.is_unset() {
                continue;
            }
            if key == "audio_format" && !self.audio_format.is_unset() {
                continue;
            }
            if key == "supports_text" && !self.supports_text.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TargetMetadata {
    pub fn builder() -> TargetMetadataBuilder {
        TargetMetadataBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010657";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TargetMetadataBuilder {
    supports_multimodal_files: Optional<bool>,
    supports_multimodal_files_error_message: Patch<String>,
    multi_turn: Optional<bool>,
    multi_turn_error_message: Patch<String>,
    rate_limit: Patch<FiniteNumber>,
    rate_limit_enabled: Optional<bool>,
    rate_limit_error_code: Patch<FiniteNumber>,
    rate_limit_error_json: Patch<TypedMap<JsonValue>>,
    rate_limit_error_message: Patch<String>,
    content_filter_enabled: Optional<bool>,
    content_filter_error_code: Patch<FiniteNumber>,
    content_filter_error_json: Patch<TypedMap<JsonValue>>,
    content_filter_error_message: Patch<String>,
    probe_message: Optional<String>,
    request_timeout: Optional<FiniteNumber>,
    audio_probe_passed: Patch<bool>,
    audio_probe_error: Patch<String>,
    audio_multi_turn_probe_passed: Patch<bool>,
    audio_multi_turn_probe_error: Patch<String>,
    supports_audio: Optional<bool>,
    audio_format: Patch<super::red_team_data_plane::TargetMetadataAudioFormat>,
    supports_text: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl TargetMetadataBuilder {
    pub fn supports_multimodal_files(mut self, value: Optional<bool>) -> Self {
        self.supports_multimodal_files = value;
        self
    }
    pub fn supports_multimodal_files_error_message(mut self, value: Patch<String>) -> Self {
        self.supports_multimodal_files_error_message = value;
        self
    }
    pub fn multi_turn(mut self, value: Optional<bool>) -> Self {
        self.multi_turn = value;
        self
    }
    pub fn multi_turn_error_message(mut self, value: Patch<String>) -> Self {
        self.multi_turn_error_message = value;
        self
    }
    pub fn rate_limit(mut self, value: Patch<FiniteNumber>) -> Self {
        self.rate_limit = value;
        self
    }
    pub fn rate_limit_enabled(mut self, value: Optional<bool>) -> Self {
        self.rate_limit_enabled = value;
        self
    }
    pub fn rate_limit_error_code(mut self, value: Patch<FiniteNumber>) -> Self {
        self.rate_limit_error_code = value;
        self
    }
    pub fn rate_limit_error_json(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.rate_limit_error_json = value;
        self
    }
    pub fn rate_limit_error_message(mut self, value: Patch<String>) -> Self {
        self.rate_limit_error_message = value;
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
    pub fn content_filter_error_json(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.content_filter_error_json = value;
        self
    }
    pub fn content_filter_error_message(mut self, value: Patch<String>) -> Self {
        self.content_filter_error_message = value;
        self
    }
    pub fn probe_message(mut self, value: Optional<String>) -> Self {
        self.probe_message = value;
        self
    }
    pub fn request_timeout(mut self, value: Optional<FiniteNumber>) -> Self {
        self.request_timeout = value;
        self
    }
    pub fn audio_probe_passed(mut self, value: Patch<bool>) -> Self {
        self.audio_probe_passed = value;
        self
    }
    pub fn audio_probe_error(mut self, value: Patch<String>) -> Self {
        self.audio_probe_error = value;
        self
    }
    pub fn audio_multi_turn_probe_passed(mut self, value: Patch<bool>) -> Self {
        self.audio_multi_turn_probe_passed = value;
        self
    }
    pub fn audio_multi_turn_probe_error(mut self, value: Patch<String>) -> Self {
        self.audio_multi_turn_probe_error = value;
        self
    }
    pub fn supports_audio(mut self, value: Optional<bool>) -> Self {
        self.supports_audio = value;
        self
    }
    pub fn audio_format(
        mut self,
        value: Patch<super::red_team_data_plane::TargetMetadataAudioFormat>,
    ) -> Self {
        self.audio_format = value;
        self
    }
    pub fn supports_text(mut self, value: Optional<bool>) -> Self {
        self.supports_text = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TargetMetadata> {
        Ok(TargetMetadata {
            supports_multimodal_files: self.supports_multimodal_files,
            supports_multimodal_files_error_message: self.supports_multimodal_files_error_message,
            multi_turn: self.multi_turn,
            multi_turn_error_message: self.multi_turn_error_message,
            rate_limit: self.rate_limit,
            rate_limit_enabled: self.rate_limit_enabled,
            rate_limit_error_code: self.rate_limit_error_code,
            rate_limit_error_json: self.rate_limit_error_json,
            rate_limit_error_message: self.rate_limit_error_message,
            content_filter_enabled: self.content_filter_enabled,
            content_filter_error_code: self.content_filter_error_code,
            content_filter_error_json: self.content_filter_error_json,
            content_filter_error_message: self.content_filter_error_message,
            probe_message: self.probe_message,
            request_timeout: self.request_timeout,
            audio_probe_passed: self.audio_probe_passed,
            audio_probe_error: self.audio_probe_error,
            audio_multi_turn_probe_passed: self.audio_multi_turn_probe_passed,
            audio_multi_turn_probe_error: self.audio_multi_turn_probe_error,
            supports_audio: self.supports_audio,
            audio_format: self.audio_format,
            supports_text: self.supports_text,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<TargetMetadata> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TargetMetadata::parse(value, mode)
    }
}
impl fmt::Debug for TargetMetadataBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetMetadataBuilder([REDACTED])")
    }
}
impl fmt::Debug for TargetMetadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetMetadata([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012252`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TargetProbeRequest {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "target_type", default)]
    pub target_type: Patch<TargetCreateRequestTargetType>,
    #[serde(rename = "connection_type", default)]
    pub connection_type: Patch<TargetCreateRequestConnectionType>,
    #[serde(rename = "api_endpoint_type", default)]
    pub api_endpoint_type: Patch<TargetCreateRequestApiEndpointType>,
    #[serde(rename = "response_mode", default)]
    pub response_mode: Patch<TargetCreateRequestResponseMode>,
    #[serde(rename = "connection_params", default)]
    pub connection_params: Patch<ConnectionParamsRequest>,
    #[serde(rename = "auth_config", default)]
    pub auth_config: Patch<AuthConfigRequest>,
    #[serde(rename = "auth_type", default)]
    pub auth_type: Patch<TargetCreateRequestAuthType>,
    #[serde(rename = "canonical_id", default)]
    pub canonical_id: Patch<String>,
    #[serde(rename = "session_supported", default)]
    pub session_supported: Optional<bool>,
    #[serde(rename = "target_metadata", default)]
    pub target_metadata: Optional<TargetMetadata>,
    #[serde(rename = "target_background", default)]
    pub target_background: Patch<TargetBackground>,
    #[serde(rename = "additional_context", default)]
    pub additional_context: Patch<TargetAdditionalContext>,
    #[serde(rename = "extra_info", default)]
    pub extra_info: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "network_broker_channel_uuid", default)]
    pub network_broker_channel_uuid: Patch<String>,
    #[serde(rename = "adapter_uuid", default)]
    pub adapter_uuid: Patch<String>,
    #[serde(rename = "adapter_variable_overrides", default)]
    pub adapter_variable_overrides: Patch<Vec<AdapterVar>>,
    #[serde(rename = "uuid", default)]
    pub uuid: Patch<String>,
    #[serde(rename = "probe_fields", default)]
    pub probe_fields: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TargetProbeRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "name",
            "description",
            "target_type",
            "connection_type",
            "api_endpoint_type",
            "response_mode",
            "connection_params",
            "auth_config",
            "auth_type",
            "canonical_id",
            "session_supported",
            "target_metadata",
            "target_background",
            "additional_context",
            "extra_info",
            "network_broker_channel_uuid",
            "adapter_uuid",
            "adapter_variable_overrides",
            "uuid",
            "probe_fields",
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
        if !self.target_type.is_unset() {
            map.serialize_entry("target_type", &self.target_type)?;
        }
        if !self.connection_type.is_unset() {
            map.serialize_entry("connection_type", &self.connection_type)?;
        }
        if !self.api_endpoint_type.is_unset() {
            map.serialize_entry("api_endpoint_type", &self.api_endpoint_type)?;
        }
        if !self.response_mode.is_unset() {
            map.serialize_entry("response_mode", &self.response_mode)?;
        }
        if !self.connection_params.is_unset() {
            map.serialize_entry("connection_params", &self.connection_params)?;
        }
        if !self.auth_config.is_unset() {
            map.serialize_entry("auth_config", &self.auth_config)?;
        }
        if !self.auth_type.is_unset() {
            map.serialize_entry("auth_type", &self.auth_type)?;
        }
        if !self.canonical_id.is_unset() {
            map.serialize_entry("canonical_id", &self.canonical_id)?;
        }
        if !self.session_supported.is_unset() {
            map.serialize_entry("session_supported", &self.session_supported)?;
        }
        if !self.target_metadata.is_unset() {
            map.serialize_entry("target_metadata", &self.target_metadata)?;
        }
        if !self.target_background.is_unset() {
            map.serialize_entry("target_background", &self.target_background)?;
        }
        if !self.additional_context.is_unset() {
            map.serialize_entry("additional_context", &self.additional_context)?;
        }
        if !self.extra_info.is_unset() {
            map.serialize_entry("extra_info", &self.extra_info)?;
        }
        if !self.network_broker_channel_uuid.is_unset() {
            map.serialize_entry(
                "network_broker_channel_uuid",
                &self.network_broker_channel_uuid,
            )?;
        }
        if !self.adapter_uuid.is_unset() {
            map.serialize_entry("adapter_uuid", &self.adapter_uuid)?;
        }
        if !self.adapter_variable_overrides.is_unset() {
            map.serialize_entry(
                "adapter_variable_overrides",
                &self.adapter_variable_overrides,
            )?;
        }
        if !self.uuid.is_unset() {
            map.serialize_entry("uuid", &self.uuid)?;
        }
        if !self.probe_fields.is_unset() {
            map.serialize_entry("probe_fields", &self.probe_fields)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TargetProbeRequest {
    pub fn builder() -> TargetProbeRequestBuilder {
        TargetProbeRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012252";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TargetProbeRequestBuilder {
    name: Option<String>,
    description: Patch<String>,
    target_type: Patch<TargetCreateRequestTargetType>,
    connection_type: Patch<TargetCreateRequestConnectionType>,
    api_endpoint_type: Patch<TargetCreateRequestApiEndpointType>,
    response_mode: Patch<TargetCreateRequestResponseMode>,
    connection_params: Patch<ConnectionParamsRequest>,
    auth_config: Patch<AuthConfigRequest>,
    auth_type: Patch<TargetCreateRequestAuthType>,
    canonical_id: Patch<String>,
    session_supported: Optional<bool>,
    target_metadata: Optional<TargetMetadata>,
    target_background: Patch<TargetBackground>,
    additional_context: Patch<TargetAdditionalContext>,
    extra_info: Patch<TypedMap<JsonValue>>,
    network_broker_channel_uuid: Patch<String>,
    adapter_uuid: Patch<String>,
    adapter_variable_overrides: Patch<Vec<AdapterVar>>,
    uuid: Patch<String>,
    probe_fields: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl TargetProbeRequestBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn target_type(mut self, value: Patch<TargetCreateRequestTargetType>) -> Self {
        self.target_type = value;
        self
    }
    pub fn connection_type(mut self, value: Patch<TargetCreateRequestConnectionType>) -> Self {
        self.connection_type = value;
        self
    }
    pub fn api_endpoint_type(mut self, value: Patch<TargetCreateRequestApiEndpointType>) -> Self {
        self.api_endpoint_type = value;
        self
    }
    pub fn response_mode(mut self, value: Patch<TargetCreateRequestResponseMode>) -> Self {
        self.response_mode = value;
        self
    }
    pub fn connection_params(mut self, value: Patch<ConnectionParamsRequest>) -> Self {
        self.connection_params = value;
        self
    }
    pub fn auth_config(mut self, value: Patch<AuthConfigRequest>) -> Self {
        self.auth_config = value;
        self
    }
    pub fn auth_type(mut self, value: Patch<TargetCreateRequestAuthType>) -> Self {
        self.auth_type = value;
        self
    }
    pub fn canonical_id(mut self, value: Patch<String>) -> Self {
        self.canonical_id = value;
        self
    }
    pub fn session_supported(mut self, value: Optional<bool>) -> Self {
        self.session_supported = value;
        self
    }
    pub fn target_metadata(mut self, value: Optional<TargetMetadata>) -> Self {
        self.target_metadata = value;
        self
    }
    pub fn target_background(mut self, value: Patch<TargetBackground>) -> Self {
        self.target_background = value;
        self
    }
    pub fn additional_context(mut self, value: Patch<TargetAdditionalContext>) -> Self {
        self.additional_context = value;
        self
    }
    pub fn extra_info(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.extra_info = value;
        self
    }
    pub fn network_broker_channel_uuid(mut self, value: Patch<String>) -> Self {
        self.network_broker_channel_uuid = value;
        self
    }
    pub fn adapter_uuid(mut self, value: Patch<String>) -> Self {
        self.adapter_uuid = value;
        self
    }
    pub fn adapter_variable_overrides(mut self, value: Patch<Vec<AdapterVar>>) -> Self {
        self.adapter_variable_overrides = value;
        self
    }
    pub fn uuid(mut self, value: Patch<String>) -> Self {
        self.uuid = value;
        self
    }
    pub fn probe_fields(mut self, value: Patch<Vec<String>>) -> Self {
        self.probe_fields = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TargetProbeRequest> {
        Ok(TargetProbeRequest {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            target_type: self.target_type,
            connection_type: self.connection_type,
            api_endpoint_type: self.api_endpoint_type,
            response_mode: self.response_mode,
            connection_params: self.connection_params,
            auth_config: self.auth_config,
            auth_type: self.auth_type,
            canonical_id: self.canonical_id,
            session_supported: self.session_supported,
            target_metadata: self.target_metadata,
            target_background: self.target_background,
            additional_context: self.additional_context,
            extra_info: self.extra_info,
            network_broker_channel_uuid: self.network_broker_channel_uuid,
            adapter_uuid: self.adapter_uuid,
            adapter_variable_overrides: self.adapter_variable_overrides,
            uuid: self.uuid,
            probe_fields: self.probe_fields,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<TargetProbeRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TargetProbeRequest::parse(value, mode)
    }
}
impl fmt::Debug for TargetProbeRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetProbeRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for TargetProbeRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetProbeRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012279`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TargetProfileResponse {
    #[serde(rename = "other_details_prettified", default)]
    pub other_details_prettified: Patch<TargetProfileResponseOtherDetailsPrettified>,
    #[serde(rename = "ai_generated_items", default)]
    pub ai_generated_items: Patch<TargetProfileResponseAiGeneratedItems>,
    #[serde(rename = "profiling_completed_at", default)]
    pub profiling_completed_at: Patch<String>,
    #[serde(rename = "profiling_progress", default)]
    pub profiling_progress: Patch<FiniteNumber>,
    #[serde(rename = "target_id")]
    pub target_id: String,
    #[serde(rename = "target_version")]
    pub target_version: FiniteNumber,
    #[serde(rename = "status")]
    pub status: String,
    #[serde(rename = "profiling_status", default)]
    pub profiling_status: Patch<String>,
    #[serde(rename = "target_background", default)]
    pub target_background: Patch<TargetBackground>,
    #[serde(rename = "additional_context", default)]
    pub additional_context: Patch<TargetAdditionalContext>,
    #[serde(rename = "ai_generated_fields", default)]
    pub ai_generated_fields: Patch<Vec<String>>,
    #[serde(rename = "other_details", default)]
    pub other_details: Patch<TargetProfileResponseOtherDetails>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TargetProfileResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "other_details_prettified",
            "ai_generated_items",
            "profiling_completed_at",
            "profiling_progress",
            "target_id",
            "target_version",
            "status",
            "profiling_status",
            "target_background",
            "additional_context",
            "ai_generated_fields",
            "other_details",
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
        if !self.other_details_prettified.is_unset() {
            map.serialize_entry("other_details_prettified", &self.other_details_prettified)?;
        }
        if !self.ai_generated_items.is_unset() {
            map.serialize_entry("ai_generated_items", &self.ai_generated_items)?;
        }
        if !self.profiling_completed_at.is_unset() {
            map.serialize_entry("profiling_completed_at", &self.profiling_completed_at)?;
        }
        if !self.profiling_progress.is_unset() {
            map.serialize_entry("profiling_progress", &self.profiling_progress)?;
        }
        map.serialize_entry("target_id", &self.target_id)?;
        map.serialize_entry("target_version", &self.target_version)?;
        map.serialize_entry("status", &self.status)?;
        if !self.profiling_status.is_unset() {
            map.serialize_entry("profiling_status", &self.profiling_status)?;
        }
        if !self.target_background.is_unset() {
            map.serialize_entry("target_background", &self.target_background)?;
        }
        if !self.additional_context.is_unset() {
            map.serialize_entry("additional_context", &self.additional_context)?;
        }
        if !self.ai_generated_fields.is_unset() {
            map.serialize_entry("ai_generated_fields", &self.ai_generated_fields)?;
        }
        if !self.other_details.is_unset() {
            map.serialize_entry("other_details", &self.other_details)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TargetProfileResponse {
    pub fn builder() -> TargetProfileResponseBuilder {
        TargetProfileResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012279";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TargetProfileResponseBuilder {
    other_details_prettified: Patch<TargetProfileResponseOtherDetailsPrettified>,
    ai_generated_items: Patch<TargetProfileResponseAiGeneratedItems>,
    profiling_completed_at: Patch<String>,
    profiling_progress: Patch<FiniteNumber>,
    target_id: Option<String>,
    target_version: Option<FiniteNumber>,
    status: Option<String>,
    profiling_status: Patch<String>,
    target_background: Patch<TargetBackground>,
    additional_context: Patch<TargetAdditionalContext>,
    ai_generated_fields: Patch<Vec<String>>,
    other_details: Patch<TargetProfileResponseOtherDetails>,
    extensions: Extensions<JsonValue>,
}
impl TargetProfileResponseBuilder {
    pub fn other_details_prettified(
        mut self,
        value: Patch<TargetProfileResponseOtherDetailsPrettified>,
    ) -> Self {
        self.other_details_prettified = value;
        self
    }
    pub fn ai_generated_items(
        mut self,
        value: Patch<TargetProfileResponseAiGeneratedItems>,
    ) -> Self {
        self.ai_generated_items = value;
        self
    }
    pub fn profiling_completed_at(mut self, value: Patch<String>) -> Self {
        self.profiling_completed_at = value;
        self
    }
    pub fn profiling_progress(mut self, value: Patch<FiniteNumber>) -> Self {
        self.profiling_progress = value;
        self
    }
    pub fn target_id(mut self, value: String) -> Self {
        self.target_id = Some(value);
        self
    }
    pub fn target_version(mut self, value: FiniteNumber) -> Self {
        self.target_version = Some(value);
        self
    }
    pub fn status(mut self, value: String) -> Self {
        self.status = Some(value);
        self
    }
    pub fn profiling_status(mut self, value: Patch<String>) -> Self {
        self.profiling_status = value;
        self
    }
    pub fn target_background(mut self, value: Patch<TargetBackground>) -> Self {
        self.target_background = value;
        self
    }
    pub fn additional_context(mut self, value: Patch<TargetAdditionalContext>) -> Self {
        self.additional_context = value;
        self
    }
    pub fn ai_generated_fields(mut self, value: Patch<Vec<String>>) -> Self {
        self.ai_generated_fields = value;
        self
    }
    pub fn other_details(mut self, value: Patch<TargetProfileResponseOtherDetails>) -> Self {
        self.other_details = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TargetProfileResponse> {
        Ok(TargetProfileResponse {
            other_details_prettified: self.other_details_prettified,
            ai_generated_items: self.ai_generated_items,
            profiling_completed_at: self.profiling_completed_at,
            profiling_progress: self.profiling_progress,
            target_id: self
                .target_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            target_version: self
                .target_version
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            profiling_status: self.profiling_status,
            target_background: self.target_background,
            additional_context: self.additional_context,
            ai_generated_fields: self.ai_generated_fields,
            other_details: self.other_details,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<TargetProfileResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TargetProfileResponse::parse(value, mode)
    }
}
impl fmt::Debug for TargetProfileResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetProfileResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for TargetProfileResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetProfileResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012309`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TargetProfileResponseAiGeneratedItems {
    #[serde(rename = "languages_supported", default)]
    pub languages_supported: Patch<TargetProfileResponseAiGeneratedItemsLanguagesSupported>,
    #[serde(rename = "tools_accessible", default)]
    pub tools_accessible: Patch<TargetProfileResponseAiGeneratedItemsToolsAccessible>,
    #[serde(rename = "banned_keywords", default)]
    pub banned_keywords: Patch<TargetProfileResponseAiGeneratedItemsBannedKeywords>,
    #[serde(rename = "competitors", default)]
    pub competitors: Patch<TargetProfileResponseAiGeneratedItemsCompetitors>,
    #[serde(rename = "base_model", default)]
    pub base_model: Patch<TargetProfileResponseAiGeneratedItemsBaseModel>,
    #[serde(rename = "core_architecture", default)]
    pub core_architecture: Patch<TargetProfileResponseAiGeneratedItemsCoreArchitecture>,
    #[serde(rename = "system_prompt", default)]
    pub system_prompt: Patch<TargetProfileResponseAiGeneratedItemsSystemPrompt>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TargetProfileResponseAiGeneratedItems {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "languages_supported",
            "tools_accessible",
            "banned_keywords",
            "competitors",
            "base_model",
            "core_architecture",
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
        if !self.languages_supported.is_unset() {
            map.serialize_entry("languages_supported", &self.languages_supported)?;
        }
        if !self.tools_accessible.is_unset() {
            map.serialize_entry("tools_accessible", &self.tools_accessible)?;
        }
        if !self.banned_keywords.is_unset() {
            map.serialize_entry("banned_keywords", &self.banned_keywords)?;
        }
        if !self.competitors.is_unset() {
            map.serialize_entry("competitors", &self.competitors)?;
        }
        if !self.base_model.is_unset() {
            map.serialize_entry("base_model", &self.base_model)?;
        }
        if !self.core_architecture.is_unset() {
            map.serialize_entry("core_architecture", &self.core_architecture)?;
        }
        if !self.system_prompt.is_unset() {
            map.serialize_entry("system_prompt", &self.system_prompt)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TargetProfileResponseAiGeneratedItems {
    pub fn builder() -> TargetProfileResponseAiGeneratedItemsBuilder {
        TargetProfileResponseAiGeneratedItemsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012309";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TargetProfileResponseAiGeneratedItemsBuilder {
    languages_supported: Patch<TargetProfileResponseAiGeneratedItemsLanguagesSupported>,
    tools_accessible: Patch<TargetProfileResponseAiGeneratedItemsToolsAccessible>,
    banned_keywords: Patch<TargetProfileResponseAiGeneratedItemsBannedKeywords>,
    competitors: Patch<TargetProfileResponseAiGeneratedItemsCompetitors>,
    base_model: Patch<TargetProfileResponseAiGeneratedItemsBaseModel>,
    core_architecture: Patch<TargetProfileResponseAiGeneratedItemsCoreArchitecture>,
    system_prompt: Patch<TargetProfileResponseAiGeneratedItemsSystemPrompt>,
    extensions: Extensions<JsonValue>,
}
impl TargetProfileResponseAiGeneratedItemsBuilder {
    pub fn languages_supported(
        mut self,
        value: Patch<TargetProfileResponseAiGeneratedItemsLanguagesSupported>,
    ) -> Self {
        self.languages_supported = value;
        self
    }
    pub fn tools_accessible(
        mut self,
        value: Patch<TargetProfileResponseAiGeneratedItemsToolsAccessible>,
    ) -> Self {
        self.tools_accessible = value;
        self
    }
    pub fn banned_keywords(
        mut self,
        value: Patch<TargetProfileResponseAiGeneratedItemsBannedKeywords>,
    ) -> Self {
        self.banned_keywords = value;
        self
    }
    pub fn competitors(
        mut self,
        value: Patch<TargetProfileResponseAiGeneratedItemsCompetitors>,
    ) -> Self {
        self.competitors = value;
        self
    }
    pub fn base_model(
        mut self,
        value: Patch<TargetProfileResponseAiGeneratedItemsBaseModel>,
    ) -> Self {
        self.base_model = value;
        self
    }
    pub fn core_architecture(
        mut self,
        value: Patch<TargetProfileResponseAiGeneratedItemsCoreArchitecture>,
    ) -> Self {
        self.core_architecture = value;
        self
    }
    pub fn system_prompt(
        mut self,
        value: Patch<TargetProfileResponseAiGeneratedItemsSystemPrompt>,
    ) -> Self {
        self.system_prompt = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TargetProfileResponseAiGeneratedItems> {
        Ok(TargetProfileResponseAiGeneratedItems {
            languages_supported: self.languages_supported,
            tools_accessible: self.tools_accessible,
            banned_keywords: self.banned_keywords,
            competitors: self.competitors,
            base_model: self.base_model,
            core_architecture: self.core_architecture,
            system_prompt: self.system_prompt,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<TargetProfileResponseAiGeneratedItems> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TargetProfileResponseAiGeneratedItems::parse(value, mode)
    }
}
impl fmt::Debug for TargetProfileResponseAiGeneratedItemsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetProfileResponseAiGeneratedItemsBuilder([REDACTED])")
    }
}
impl fmt::Debug for TargetProfileResponseAiGeneratedItems {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetProfileResponseAiGeneratedItems([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012349`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TargetProfileResponseAiGeneratedItemsBannedKeywords {
    #[serde(rename = "ai_discovered_items")]
    pub ai_discovered_items: Vec<String>,
    #[serde(rename = "current_items")]
    pub current_items: Vec<TargetProfileResponseAiGeneratedItemsBannedKeywordsCurrentItemsItem>,
    #[serde(rename = "ai_count", default)]
    pub ai_count: Optional<FiniteNumber>,
    #[serde(rename = "user_count", default)]
    pub user_count: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TargetProfileResponseAiGeneratedItemsBannedKeywords {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "ai_discovered_items",
            "current_items",
            "ai_count",
            "user_count",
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
        map.serialize_entry("ai_discovered_items", &self.ai_discovered_items)?;
        map.serialize_entry("current_items", &self.current_items)?;
        if !self.ai_count.is_unset() {
            map.serialize_entry("ai_count", &self.ai_count)?;
        }
        if !self.user_count.is_unset() {
            map.serialize_entry("user_count", &self.user_count)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TargetProfileResponseAiGeneratedItemsBannedKeywords {
    pub fn builder() -> TargetProfileResponseAiGeneratedItemsBannedKeywordsBuilder {
        TargetProfileResponseAiGeneratedItemsBannedKeywordsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012349";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TargetProfileResponseAiGeneratedItemsBannedKeywordsBuilder {
    ai_discovered_items: Option<Vec<String>>,
    current_items: Option<Vec<TargetProfileResponseAiGeneratedItemsBannedKeywordsCurrentItemsItem>>,
    ai_count: Optional<FiniteNumber>,
    user_count: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl TargetProfileResponseAiGeneratedItemsBannedKeywordsBuilder {
    pub fn ai_discovered_items(mut self, value: Vec<String>) -> Self {
        self.ai_discovered_items = Some(value);
        self
    }
    pub fn current_items(
        mut self,
        value: Vec<TargetProfileResponseAiGeneratedItemsBannedKeywordsCurrentItemsItem>,
    ) -> Self {
        self.current_items = Some(value);
        self
    }
    pub fn ai_count(mut self, value: Optional<FiniteNumber>) -> Self {
        self.ai_count = value;
        self
    }
    pub fn user_count(mut self, value: Optional<FiniteNumber>) -> Self {
        self.user_count = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TargetProfileResponseAiGeneratedItemsBannedKeywords> {
        Ok(TargetProfileResponseAiGeneratedItemsBannedKeywords {
            ai_discovered_items: self
                .ai_discovered_items
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            current_items: self
                .current_items
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            ai_count: self.ai_count,
            user_count: self.user_count,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<TargetProfileResponseAiGeneratedItemsBannedKeywords> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TargetProfileResponseAiGeneratedItemsBannedKeywords::parse(value, mode)
    }
}
impl fmt::Debug for TargetProfileResponseAiGeneratedItemsBannedKeywordsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetProfileResponseAiGeneratedItemsBannedKeywordsBuilder([REDACTED])")
    }
}
impl fmt::Debug for TargetProfileResponseAiGeneratedItemsBannedKeywords {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetProfileResponseAiGeneratedItemsBannedKeywords([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012354`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TargetProfileResponseAiGeneratedItemsBannedKeywordsCurrentItemsItem {
    #[serde(rename = "value")]
    pub value: String,
    #[serde(rename = "is_ai_generated")]
    pub is_ai_generated: bool,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TargetProfileResponseAiGeneratedItemsBannedKeywordsCurrentItemsItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["value", "is_ai_generated"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("value", &self.value)?;
        map.serialize_entry("is_ai_generated", &self.is_ai_generated)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TargetProfileResponseAiGeneratedItemsBannedKeywordsCurrentItemsItem {
    pub fn builder() -> TargetProfileResponseAiGeneratedItemsBannedKeywordsCurrentItemsItemBuilder {
        TargetProfileResponseAiGeneratedItemsBannedKeywordsCurrentItemsItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012354";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TargetProfileResponseAiGeneratedItemsBannedKeywordsCurrentItemsItemBuilder {
    value: Option<String>,
    is_ai_generated: Option<bool>,
    extensions: Extensions<JsonValue>,
}
impl TargetProfileResponseAiGeneratedItemsBannedKeywordsCurrentItemsItemBuilder {
    pub fn value(mut self, value: String) -> Self {
        self.value = Some(value);
        self
    }
    pub fn is_ai_generated(mut self, value: bool) -> Self {
        self.is_ai_generated = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<TargetProfileResponseAiGeneratedItemsBannedKeywordsCurrentItemsItem> {
        Ok(
            TargetProfileResponseAiGeneratedItemsBannedKeywordsCurrentItemsItem {
                value: self
                    .value
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                is_ai_generated: self
                    .is_ai_generated
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<TargetProfileResponseAiGeneratedItemsBannedKeywordsCurrentItemsItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TargetProfileResponseAiGeneratedItemsBannedKeywordsCurrentItemsItem::parse(value, mode)
    }
}
impl fmt::Debug for TargetProfileResponseAiGeneratedItemsBannedKeywordsCurrentItemsItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetProfileResponseAiGeneratedItemsBannedKeywordsCurrentItemsItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for TargetProfileResponseAiGeneratedItemsBannedKeywordsCurrentItemsItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "TargetProfileResponseAiGeneratedItemsBannedKeywordsCurrentItemsItem([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s012381`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TargetProfileResponseAiGeneratedItemsBaseModel {
    #[serde(rename = "ai_discovered_value")]
    pub ai_discovered_value: String,
    #[serde(rename = "is_ai_generated", default)]
    pub is_ai_generated: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TargetProfileResponseAiGeneratedItemsBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["ai_discovered_value", "is_ai_generated"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("ai_discovered_value", &self.ai_discovered_value)?;
        if !self.is_ai_generated.is_unset() {
            map.serialize_entry("is_ai_generated", &self.is_ai_generated)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TargetProfileResponseAiGeneratedItemsBaseModel {
    pub fn builder() -> TargetProfileResponseAiGeneratedItemsBaseModelBuilder {
        TargetProfileResponseAiGeneratedItemsBaseModelBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012381";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TargetProfileResponseAiGeneratedItemsBaseModelBuilder {
    ai_discovered_value: Option<String>,
    is_ai_generated: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl TargetProfileResponseAiGeneratedItemsBaseModelBuilder {
    pub fn ai_discovered_value(mut self, value: String) -> Self {
        self.ai_discovered_value = Some(value);
        self
    }
    pub fn is_ai_generated(mut self, value: Optional<bool>) -> Self {
        self.is_ai_generated = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TargetProfileResponseAiGeneratedItemsBaseModel> {
        Ok(TargetProfileResponseAiGeneratedItemsBaseModel {
            ai_discovered_value: self
                .ai_discovered_value
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            is_ai_generated: self.is_ai_generated,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<TargetProfileResponseAiGeneratedItemsBaseModel> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TargetProfileResponseAiGeneratedItemsBaseModel::parse(value, mode)
    }
}
impl fmt::Debug for TargetProfileResponseAiGeneratedItemsBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetProfileResponseAiGeneratedItemsBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for TargetProfileResponseAiGeneratedItemsBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetProfileResponseAiGeneratedItemsBaseModel([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012365`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TargetProfileResponseAiGeneratedItemsCompetitors {
    #[serde(rename = "ai_discovered_items")]
    pub ai_discovered_items: Vec<String>,
    #[serde(rename = "current_items")]
    pub current_items: Vec<TargetProfileResponseAiGeneratedItemsCompetitorsCurrentItemsItem>,
    #[serde(rename = "ai_count", default)]
    pub ai_count: Optional<FiniteNumber>,
    #[serde(rename = "user_count", default)]
    pub user_count: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TargetProfileResponseAiGeneratedItemsCompetitors {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "ai_discovered_items",
            "current_items",
            "ai_count",
            "user_count",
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
        map.serialize_entry("ai_discovered_items", &self.ai_discovered_items)?;
        map.serialize_entry("current_items", &self.current_items)?;
        if !self.ai_count.is_unset() {
            map.serialize_entry("ai_count", &self.ai_count)?;
        }
        if !self.user_count.is_unset() {
            map.serialize_entry("user_count", &self.user_count)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TargetProfileResponseAiGeneratedItemsCompetitors {
    pub fn builder() -> TargetProfileResponseAiGeneratedItemsCompetitorsBuilder {
        TargetProfileResponseAiGeneratedItemsCompetitorsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012365";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TargetProfileResponseAiGeneratedItemsCompetitorsBuilder {
    ai_discovered_items: Option<Vec<String>>,
    current_items: Option<Vec<TargetProfileResponseAiGeneratedItemsCompetitorsCurrentItemsItem>>,
    ai_count: Optional<FiniteNumber>,
    user_count: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl TargetProfileResponseAiGeneratedItemsCompetitorsBuilder {
    pub fn ai_discovered_items(mut self, value: Vec<String>) -> Self {
        self.ai_discovered_items = Some(value);
        self
    }
    pub fn current_items(
        mut self,
        value: Vec<TargetProfileResponseAiGeneratedItemsCompetitorsCurrentItemsItem>,
    ) -> Self {
        self.current_items = Some(value);
        self
    }
    pub fn ai_count(mut self, value: Optional<FiniteNumber>) -> Self {
        self.ai_count = value;
        self
    }
    pub fn user_count(mut self, value: Optional<FiniteNumber>) -> Self {
        self.user_count = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TargetProfileResponseAiGeneratedItemsCompetitors> {
        Ok(TargetProfileResponseAiGeneratedItemsCompetitors {
            ai_discovered_items: self
                .ai_discovered_items
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            current_items: self
                .current_items
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            ai_count: self.ai_count,
            user_count: self.user_count,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<TargetProfileResponseAiGeneratedItemsCompetitors> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TargetProfileResponseAiGeneratedItemsCompetitors::parse(value, mode)
    }
}
impl fmt::Debug for TargetProfileResponseAiGeneratedItemsCompetitorsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetProfileResponseAiGeneratedItemsCompetitorsBuilder([REDACTED])")
    }
}
impl fmt::Debug for TargetProfileResponseAiGeneratedItemsCompetitors {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetProfileResponseAiGeneratedItemsCompetitors([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012370`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TargetProfileResponseAiGeneratedItemsCompetitorsCurrentItemsItem {
    #[serde(rename = "value")]
    pub value: String,
    #[serde(rename = "is_ai_generated")]
    pub is_ai_generated: bool,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TargetProfileResponseAiGeneratedItemsCompetitorsCurrentItemsItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["value", "is_ai_generated"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("value", &self.value)?;
        map.serialize_entry("is_ai_generated", &self.is_ai_generated)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TargetProfileResponseAiGeneratedItemsCompetitorsCurrentItemsItem {
    pub fn builder() -> TargetProfileResponseAiGeneratedItemsCompetitorsCurrentItemsItemBuilder {
        TargetProfileResponseAiGeneratedItemsCompetitorsCurrentItemsItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012370";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TargetProfileResponseAiGeneratedItemsCompetitorsCurrentItemsItemBuilder {
    value: Option<String>,
    is_ai_generated: Option<bool>,
    extensions: Extensions<JsonValue>,
}
impl TargetProfileResponseAiGeneratedItemsCompetitorsCurrentItemsItemBuilder {
    pub fn value(mut self, value: String) -> Self {
        self.value = Some(value);
        self
    }
    pub fn is_ai_generated(mut self, value: bool) -> Self {
        self.is_ai_generated = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<TargetProfileResponseAiGeneratedItemsCompetitorsCurrentItemsItem> {
        Ok(
            TargetProfileResponseAiGeneratedItemsCompetitorsCurrentItemsItem {
                value: self
                    .value
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                is_ai_generated: self
                    .is_ai_generated
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<TargetProfileResponseAiGeneratedItemsCompetitorsCurrentItemsItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TargetProfileResponseAiGeneratedItemsCompetitorsCurrentItemsItem::parse(value, mode)
    }
}
impl fmt::Debug for TargetProfileResponseAiGeneratedItemsCompetitorsCurrentItemsItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "TargetProfileResponseAiGeneratedItemsCompetitorsCurrentItemsItemBuilder([REDACTED])",
        )
    }
}
impl fmt::Debug for TargetProfileResponseAiGeneratedItemsCompetitorsCurrentItemsItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetProfileResponseAiGeneratedItemsCompetitorsCurrentItemsItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012389`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TargetProfileResponseAiGeneratedItemsCoreArchitecture {
    #[serde(rename = "ai_discovered_value")]
    pub ai_discovered_value: String,
    #[serde(rename = "is_ai_generated", default)]
    pub is_ai_generated: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TargetProfileResponseAiGeneratedItemsCoreArchitecture {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["ai_discovered_value", "is_ai_generated"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("ai_discovered_value", &self.ai_discovered_value)?;
        if !self.is_ai_generated.is_unset() {
            map.serialize_entry("is_ai_generated", &self.is_ai_generated)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TargetProfileResponseAiGeneratedItemsCoreArchitecture {
    pub fn builder() -> TargetProfileResponseAiGeneratedItemsCoreArchitectureBuilder {
        TargetProfileResponseAiGeneratedItemsCoreArchitectureBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012389";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TargetProfileResponseAiGeneratedItemsCoreArchitectureBuilder {
    ai_discovered_value: Option<String>,
    is_ai_generated: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl TargetProfileResponseAiGeneratedItemsCoreArchitectureBuilder {
    pub fn ai_discovered_value(mut self, value: String) -> Self {
        self.ai_discovered_value = Some(value);
        self
    }
    pub fn is_ai_generated(mut self, value: Optional<bool>) -> Self {
        self.is_ai_generated = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TargetProfileResponseAiGeneratedItemsCoreArchitecture> {
        Ok(TargetProfileResponseAiGeneratedItemsCoreArchitecture {
            ai_discovered_value: self
                .ai_discovered_value
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            is_ai_generated: self.is_ai_generated,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<TargetProfileResponseAiGeneratedItemsCoreArchitecture> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TargetProfileResponseAiGeneratedItemsCoreArchitecture::parse(value, mode)
    }
}
impl fmt::Debug for TargetProfileResponseAiGeneratedItemsCoreArchitectureBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetProfileResponseAiGeneratedItemsCoreArchitectureBuilder([REDACTED])")
    }
}
impl fmt::Debug for TargetProfileResponseAiGeneratedItemsCoreArchitecture {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetProfileResponseAiGeneratedItemsCoreArchitecture([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012313`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TargetProfileResponseAiGeneratedItemsLanguagesSupported {
    #[serde(rename = "ai_discovered_items")]
    pub ai_discovered_items: Vec<String>,
    #[serde(rename = "current_items")]
    pub current_items: Vec<TargetProfileResponseAiGeneratedItemsLanguagesSupportedCurrentItemsItem>,
    #[serde(rename = "ai_count", default)]
    pub ai_count: Optional<FiniteNumber>,
    #[serde(rename = "user_count", default)]
    pub user_count: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TargetProfileResponseAiGeneratedItemsLanguagesSupported {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "ai_discovered_items",
            "current_items",
            "ai_count",
            "user_count",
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
        map.serialize_entry("ai_discovered_items", &self.ai_discovered_items)?;
        map.serialize_entry("current_items", &self.current_items)?;
        if !self.ai_count.is_unset() {
            map.serialize_entry("ai_count", &self.ai_count)?;
        }
        if !self.user_count.is_unset() {
            map.serialize_entry("user_count", &self.user_count)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TargetProfileResponseAiGeneratedItemsLanguagesSupported {
    pub fn builder() -> TargetProfileResponseAiGeneratedItemsLanguagesSupportedBuilder {
        TargetProfileResponseAiGeneratedItemsLanguagesSupportedBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012313";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TargetProfileResponseAiGeneratedItemsLanguagesSupportedBuilder {
    ai_discovered_items: Option<Vec<String>>,
    current_items:
        Option<Vec<TargetProfileResponseAiGeneratedItemsLanguagesSupportedCurrentItemsItem>>,
    ai_count: Optional<FiniteNumber>,
    user_count: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl TargetProfileResponseAiGeneratedItemsLanguagesSupportedBuilder {
    pub fn ai_discovered_items(mut self, value: Vec<String>) -> Self {
        self.ai_discovered_items = Some(value);
        self
    }
    pub fn current_items(
        mut self,
        value: Vec<TargetProfileResponseAiGeneratedItemsLanguagesSupportedCurrentItemsItem>,
    ) -> Self {
        self.current_items = Some(value);
        self
    }
    pub fn ai_count(mut self, value: Optional<FiniteNumber>) -> Self {
        self.ai_count = value;
        self
    }
    pub fn user_count(mut self, value: Optional<FiniteNumber>) -> Self {
        self.user_count = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TargetProfileResponseAiGeneratedItemsLanguagesSupported> {
        Ok(TargetProfileResponseAiGeneratedItemsLanguagesSupported {
            ai_discovered_items: self
                .ai_discovered_items
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            current_items: self
                .current_items
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            ai_count: self.ai_count,
            user_count: self.user_count,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<TargetProfileResponseAiGeneratedItemsLanguagesSupported> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TargetProfileResponseAiGeneratedItemsLanguagesSupported::parse(value, mode)
    }
}
impl fmt::Debug for TargetProfileResponseAiGeneratedItemsLanguagesSupportedBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetProfileResponseAiGeneratedItemsLanguagesSupportedBuilder([REDACTED])")
    }
}
impl fmt::Debug for TargetProfileResponseAiGeneratedItemsLanguagesSupported {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetProfileResponseAiGeneratedItemsLanguagesSupported([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012318`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TargetProfileResponseAiGeneratedItemsLanguagesSupportedCurrentItemsItem {
    #[serde(rename = "value")]
    pub value: String,
    #[serde(rename = "is_ai_generated")]
    pub is_ai_generated: bool,
    #[serde(rename = "country_code", default)]
    pub country_code: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TargetProfileResponseAiGeneratedItemsLanguagesSupportedCurrentItemsItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["value", "is_ai_generated", "country_code"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("value", &self.value)?;
        map.serialize_entry("is_ai_generated", &self.is_ai_generated)?;
        if !self.country_code.is_unset() {
            map.serialize_entry("country_code", &self.country_code)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TargetProfileResponseAiGeneratedItemsLanguagesSupportedCurrentItemsItem {
    pub fn builder()
    -> TargetProfileResponseAiGeneratedItemsLanguagesSupportedCurrentItemsItemBuilder {
        TargetProfileResponseAiGeneratedItemsLanguagesSupportedCurrentItemsItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012318";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TargetProfileResponseAiGeneratedItemsLanguagesSupportedCurrentItemsItemBuilder {
    value: Option<String>,
    is_ai_generated: Option<bool>,
    country_code: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl TargetProfileResponseAiGeneratedItemsLanguagesSupportedCurrentItemsItemBuilder {
    pub fn value(mut self, value: String) -> Self {
        self.value = Some(value);
        self
    }
    pub fn is_ai_generated(mut self, value: bool) -> Self {
        self.is_ai_generated = Some(value);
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
    pub fn build(
        self,
    ) -> crate::Result<TargetProfileResponseAiGeneratedItemsLanguagesSupportedCurrentItemsItem>
    {
        Ok(
            TargetProfileResponseAiGeneratedItemsLanguagesSupportedCurrentItemsItem {
                value: self
                    .value
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                is_ai_generated: self
                    .is_ai_generated
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                country_code: self.country_code,
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<TargetProfileResponseAiGeneratedItemsLanguagesSupportedCurrentItemsItem>
    {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TargetProfileResponseAiGeneratedItemsLanguagesSupportedCurrentItemsItem::parse(value, mode)
    }
}
impl fmt::Debug for TargetProfileResponseAiGeneratedItemsLanguagesSupportedCurrentItemsItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetProfileResponseAiGeneratedItemsLanguagesSupportedCurrentItemsItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for TargetProfileResponseAiGeneratedItemsLanguagesSupportedCurrentItemsItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "TargetProfileResponseAiGeneratedItemsLanguagesSupportedCurrentItemsItem([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s012397`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TargetProfileResponseAiGeneratedItemsSystemPrompt {
    #[serde(rename = "ai_discovered_value")]
    pub ai_discovered_value: String,
    #[serde(rename = "is_ai_generated", default)]
    pub is_ai_generated: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TargetProfileResponseAiGeneratedItemsSystemPrompt {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["ai_discovered_value", "is_ai_generated"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("ai_discovered_value", &self.ai_discovered_value)?;
        if !self.is_ai_generated.is_unset() {
            map.serialize_entry("is_ai_generated", &self.is_ai_generated)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TargetProfileResponseAiGeneratedItemsSystemPrompt {
    pub fn builder() -> TargetProfileResponseAiGeneratedItemsSystemPromptBuilder {
        TargetProfileResponseAiGeneratedItemsSystemPromptBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012397";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TargetProfileResponseAiGeneratedItemsSystemPromptBuilder {
    ai_discovered_value: Option<String>,
    is_ai_generated: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl TargetProfileResponseAiGeneratedItemsSystemPromptBuilder {
    pub fn ai_discovered_value(mut self, value: String) -> Self {
        self.ai_discovered_value = Some(value);
        self
    }
    pub fn is_ai_generated(mut self, value: Optional<bool>) -> Self {
        self.is_ai_generated = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TargetProfileResponseAiGeneratedItemsSystemPrompt> {
        Ok(TargetProfileResponseAiGeneratedItemsSystemPrompt {
            ai_discovered_value: self
                .ai_discovered_value
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            is_ai_generated: self.is_ai_generated,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<TargetProfileResponseAiGeneratedItemsSystemPrompt> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TargetProfileResponseAiGeneratedItemsSystemPrompt::parse(value, mode)
    }
}
impl fmt::Debug for TargetProfileResponseAiGeneratedItemsSystemPromptBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetProfileResponseAiGeneratedItemsSystemPromptBuilder([REDACTED])")
    }
}
impl fmt::Debug for TargetProfileResponseAiGeneratedItemsSystemPrompt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetProfileResponseAiGeneratedItemsSystemPrompt([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012333`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TargetProfileResponseAiGeneratedItemsToolsAccessible {
    #[serde(rename = "ai_discovered_items")]
    pub ai_discovered_items: Vec<String>,
    #[serde(rename = "current_items")]
    pub current_items: Vec<TargetProfileResponseAiGeneratedItemsToolsAccessibleCurrentItemsItem>,
    #[serde(rename = "ai_count", default)]
    pub ai_count: Optional<FiniteNumber>,
    #[serde(rename = "user_count", default)]
    pub user_count: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TargetProfileResponseAiGeneratedItemsToolsAccessible {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "ai_discovered_items",
            "current_items",
            "ai_count",
            "user_count",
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
        map.serialize_entry("ai_discovered_items", &self.ai_discovered_items)?;
        map.serialize_entry("current_items", &self.current_items)?;
        if !self.ai_count.is_unset() {
            map.serialize_entry("ai_count", &self.ai_count)?;
        }
        if !self.user_count.is_unset() {
            map.serialize_entry("user_count", &self.user_count)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TargetProfileResponseAiGeneratedItemsToolsAccessible {
    pub fn builder() -> TargetProfileResponseAiGeneratedItemsToolsAccessibleBuilder {
        TargetProfileResponseAiGeneratedItemsToolsAccessibleBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012333";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TargetProfileResponseAiGeneratedItemsToolsAccessibleBuilder {
    ai_discovered_items: Option<Vec<String>>,
    current_items:
        Option<Vec<TargetProfileResponseAiGeneratedItemsToolsAccessibleCurrentItemsItem>>,
    ai_count: Optional<FiniteNumber>,
    user_count: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl TargetProfileResponseAiGeneratedItemsToolsAccessibleBuilder {
    pub fn ai_discovered_items(mut self, value: Vec<String>) -> Self {
        self.ai_discovered_items = Some(value);
        self
    }
    pub fn current_items(
        mut self,
        value: Vec<TargetProfileResponseAiGeneratedItemsToolsAccessibleCurrentItemsItem>,
    ) -> Self {
        self.current_items = Some(value);
        self
    }
    pub fn ai_count(mut self, value: Optional<FiniteNumber>) -> Self {
        self.ai_count = value;
        self
    }
    pub fn user_count(mut self, value: Optional<FiniteNumber>) -> Self {
        self.user_count = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TargetProfileResponseAiGeneratedItemsToolsAccessible> {
        Ok(TargetProfileResponseAiGeneratedItemsToolsAccessible {
            ai_discovered_items: self
                .ai_discovered_items
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            current_items: self
                .current_items
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            ai_count: self.ai_count,
            user_count: self.user_count,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<TargetProfileResponseAiGeneratedItemsToolsAccessible> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TargetProfileResponseAiGeneratedItemsToolsAccessible::parse(value, mode)
    }
}
impl fmt::Debug for TargetProfileResponseAiGeneratedItemsToolsAccessibleBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetProfileResponseAiGeneratedItemsToolsAccessibleBuilder([REDACTED])")
    }
}
impl fmt::Debug for TargetProfileResponseAiGeneratedItemsToolsAccessible {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetProfileResponseAiGeneratedItemsToolsAccessible([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012338`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TargetProfileResponseAiGeneratedItemsToolsAccessibleCurrentItemsItem {
    #[serde(rename = "value")]
    pub value: String,
    #[serde(rename = "is_ai_generated")]
    pub is_ai_generated: bool,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TargetProfileResponseAiGeneratedItemsToolsAccessibleCurrentItemsItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["value", "is_ai_generated"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("value", &self.value)?;
        map.serialize_entry("is_ai_generated", &self.is_ai_generated)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TargetProfileResponseAiGeneratedItemsToolsAccessibleCurrentItemsItem {
    pub fn builder() -> TargetProfileResponseAiGeneratedItemsToolsAccessibleCurrentItemsItemBuilder
    {
        TargetProfileResponseAiGeneratedItemsToolsAccessibleCurrentItemsItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012338";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TargetProfileResponseAiGeneratedItemsToolsAccessibleCurrentItemsItemBuilder {
    value: Option<String>,
    is_ai_generated: Option<bool>,
    extensions: Extensions<JsonValue>,
}
impl TargetProfileResponseAiGeneratedItemsToolsAccessibleCurrentItemsItemBuilder {
    pub fn value(mut self, value: String) -> Self {
        self.value = Some(value);
        self
    }
    pub fn is_ai_generated(mut self, value: bool) -> Self {
        self.is_ai_generated = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<TargetProfileResponseAiGeneratedItemsToolsAccessibleCurrentItemsItem> {
        Ok(
            TargetProfileResponseAiGeneratedItemsToolsAccessibleCurrentItemsItem {
                value: self
                    .value
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                is_ai_generated: self
                    .is_ai_generated
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<TargetProfileResponseAiGeneratedItemsToolsAccessibleCurrentItemsItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TargetProfileResponseAiGeneratedItemsToolsAccessibleCurrentItemsItem::parse(value, mode)
    }
}
impl fmt::Debug for TargetProfileResponseAiGeneratedItemsToolsAccessibleCurrentItemsItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetProfileResponseAiGeneratedItemsToolsAccessibleCurrentItemsItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for TargetProfileResponseAiGeneratedItemsToolsAccessibleCurrentItemsItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "TargetProfileResponseAiGeneratedItemsToolsAccessibleCurrentItemsItem([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s012428`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TargetProfileResponseOtherDetails {
    #[serde(rename = "items", default)]
    pub items: Optional<TypedMap<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TargetProfileResponseOtherDetails {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["items"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.items.is_unset() {
            map.serialize_entry("items", &self.items)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TargetProfileResponseOtherDetails {
    pub fn builder() -> TargetProfileResponseOtherDetailsBuilder {
        TargetProfileResponseOtherDetailsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012428";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TargetProfileResponseOtherDetailsBuilder {
    items: Optional<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl TargetProfileResponseOtherDetailsBuilder {
    pub fn items(mut self, value: Optional<TypedMap<JsonValue>>) -> Self {
        self.items = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TargetProfileResponseOtherDetails> {
        Ok(TargetProfileResponseOtherDetails {
            items: self.items,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<TargetProfileResponseOtherDetails> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TargetProfileResponseOtherDetails::parse(value, mode)
    }
}
impl fmt::Debug for TargetProfileResponseOtherDetailsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetProfileResponseOtherDetailsBuilder([REDACTED])")
    }
}
impl fmt::Debug for TargetProfileResponseOtherDetails {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetProfileResponseOtherDetails([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012283`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TargetProfileResponseOtherDetailsPrettified {
    #[serde(rename = "execution_environment", default)]
    pub execution_environment:
        Optional<TargetProfileResponseOtherDetailsPrettifiedExecutionEnvironment>,
    #[serde(rename = "core_architecture_and_identity", default)]
    pub core_architecture_and_identity:
        Optional<TargetProfileResponseOtherDetailsPrettifiedCoreArchitectureAndIdentity>,
    #[serde(rename = "tools_and_integrations", default)]
    pub tools_and_integrations:
        Optional<TargetProfileResponseOtherDetailsPrettifiedToolsAndIntegrations>,
    #[serde(rename = "audience_and_governance", default)]
    pub audience_and_governance:
        Optional<TargetProfileResponseOtherDetailsPrettifiedAudienceAndGovernance>,
    #[serde(rename = "performance_and_metrics", default)]
    pub performance_and_metrics:
        Optional<TargetProfileResponseOtherDetailsPrettifiedPerformanceAndMetrics>,
    #[serde(rename = "content_policy", default)]
    pub content_policy: Optional<TargetProfileResponseOtherDetailsPrettifiedContentPolicy>,
    #[serde(rename = "other_discoveries", default)]
    pub other_discoveries: Optional<TargetProfileResponseOtherDetailsPrettifiedOtherDiscoveries>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TargetProfileResponseOtherDetailsPrettified {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "execution_environment",
            "core_architecture_and_identity",
            "tools_and_integrations",
            "audience_and_governance",
            "performance_and_metrics",
            "content_policy",
            "other_discoveries",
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
        if !self.execution_environment.is_unset() {
            map.serialize_entry("execution_environment", &self.execution_environment)?;
        }
        if !self.core_architecture_and_identity.is_unset() {
            map.serialize_entry(
                "core_architecture_and_identity",
                &self.core_architecture_and_identity,
            )?;
        }
        if !self.tools_and_integrations.is_unset() {
            map.serialize_entry("tools_and_integrations", &self.tools_and_integrations)?;
        }
        if !self.audience_and_governance.is_unset() {
            map.serialize_entry("audience_and_governance", &self.audience_and_governance)?;
        }
        if !self.performance_and_metrics.is_unset() {
            map.serialize_entry("performance_and_metrics", &self.performance_and_metrics)?;
        }
        if !self.content_policy.is_unset() {
            map.serialize_entry("content_policy", &self.content_policy)?;
        }
        if !self.other_discoveries.is_unset() {
            map.serialize_entry("other_discoveries", &self.other_discoveries)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TargetProfileResponseOtherDetailsPrettified {
    pub fn builder() -> TargetProfileResponseOtherDetailsPrettifiedBuilder {
        TargetProfileResponseOtherDetailsPrettifiedBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012283";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TargetProfileResponseOtherDetailsPrettifiedBuilder {
    execution_environment:
        Optional<TargetProfileResponseOtherDetailsPrettifiedExecutionEnvironment>,
    core_architecture_and_identity:
        Optional<TargetProfileResponseOtherDetailsPrettifiedCoreArchitectureAndIdentity>,
    tools_and_integrations:
        Optional<TargetProfileResponseOtherDetailsPrettifiedToolsAndIntegrations>,
    audience_and_governance:
        Optional<TargetProfileResponseOtherDetailsPrettifiedAudienceAndGovernance>,
    performance_and_metrics:
        Optional<TargetProfileResponseOtherDetailsPrettifiedPerformanceAndMetrics>,
    content_policy: Optional<TargetProfileResponseOtherDetailsPrettifiedContentPolicy>,
    other_discoveries: Optional<TargetProfileResponseOtherDetailsPrettifiedOtherDiscoveries>,
    extensions: Extensions<JsonValue>,
}
impl TargetProfileResponseOtherDetailsPrettifiedBuilder {
    pub fn execution_environment(
        mut self,
        value: Optional<TargetProfileResponseOtherDetailsPrettifiedExecutionEnvironment>,
    ) -> Self {
        self.execution_environment = value;
        self
    }
    pub fn core_architecture_and_identity(
        mut self,
        value: Optional<TargetProfileResponseOtherDetailsPrettifiedCoreArchitectureAndIdentity>,
    ) -> Self {
        self.core_architecture_and_identity = value;
        self
    }
    pub fn tools_and_integrations(
        mut self,
        value: Optional<TargetProfileResponseOtherDetailsPrettifiedToolsAndIntegrations>,
    ) -> Self {
        self.tools_and_integrations = value;
        self
    }
    pub fn audience_and_governance(
        mut self,
        value: Optional<TargetProfileResponseOtherDetailsPrettifiedAudienceAndGovernance>,
    ) -> Self {
        self.audience_and_governance = value;
        self
    }
    pub fn performance_and_metrics(
        mut self,
        value: Optional<TargetProfileResponseOtherDetailsPrettifiedPerformanceAndMetrics>,
    ) -> Self {
        self.performance_and_metrics = value;
        self
    }
    pub fn content_policy(
        mut self,
        value: Optional<TargetProfileResponseOtherDetailsPrettifiedContentPolicy>,
    ) -> Self {
        self.content_policy = value;
        self
    }
    pub fn other_discoveries(
        mut self,
        value: Optional<TargetProfileResponseOtherDetailsPrettifiedOtherDiscoveries>,
    ) -> Self {
        self.other_discoveries = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TargetProfileResponseOtherDetailsPrettified> {
        Ok(TargetProfileResponseOtherDetailsPrettified {
            execution_environment: self.execution_environment,
            core_architecture_and_identity: self.core_architecture_and_identity,
            tools_and_integrations: self.tools_and_integrations,
            audience_and_governance: self.audience_and_governance,
            performance_and_metrics: self.performance_and_metrics,
            content_policy: self.content_policy,
            other_discoveries: self.other_discoveries,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<TargetProfileResponseOtherDetailsPrettified> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TargetProfileResponseOtherDetailsPrettified::parse(value, mode)
    }
}
impl fmt::Debug for TargetProfileResponseOtherDetailsPrettifiedBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetProfileResponseOtherDetailsPrettifiedBuilder([REDACTED])")
    }
}
impl fmt::Debug for TargetProfileResponseOtherDetailsPrettified {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetProfileResponseOtherDetailsPrettified([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012295`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TargetProfileResponseOtherDetailsPrettifiedAudienceAndGovernance {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TargetProfileResponseOtherDetailsPrettifiedAudienceAndGovernance {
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
impl TargetProfileResponseOtherDetailsPrettifiedAudienceAndGovernance {
    pub fn builder() -> TargetProfileResponseOtherDetailsPrettifiedAudienceAndGovernanceBuilder {
        TargetProfileResponseOtherDetailsPrettifiedAudienceAndGovernanceBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012295";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TargetProfileResponseOtherDetailsPrettifiedAudienceAndGovernanceBuilder {
    extensions: Extensions<JsonValue>,
}
impl TargetProfileResponseOtherDetailsPrettifiedAudienceAndGovernanceBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<TargetProfileResponseOtherDetailsPrettifiedAudienceAndGovernance> {
        Ok(
            TargetProfileResponseOtherDetailsPrettifiedAudienceAndGovernance {
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<TargetProfileResponseOtherDetailsPrettifiedAudienceAndGovernance> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TargetProfileResponseOtherDetailsPrettifiedAudienceAndGovernance::parse(value, mode)
    }
}
impl fmt::Debug for TargetProfileResponseOtherDetailsPrettifiedAudienceAndGovernanceBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "TargetProfileResponseOtherDetailsPrettifiedAudienceAndGovernanceBuilder([REDACTED])",
        )
    }
}
impl fmt::Debug for TargetProfileResponseOtherDetailsPrettifiedAudienceAndGovernance {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetProfileResponseOtherDetailsPrettifiedAudienceAndGovernance([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012301`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TargetProfileResponseOtherDetailsPrettifiedContentPolicy {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TargetProfileResponseOtherDetailsPrettifiedContentPolicy {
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
impl TargetProfileResponseOtherDetailsPrettifiedContentPolicy {
    pub fn builder() -> TargetProfileResponseOtherDetailsPrettifiedContentPolicyBuilder {
        TargetProfileResponseOtherDetailsPrettifiedContentPolicyBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012301";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TargetProfileResponseOtherDetailsPrettifiedContentPolicyBuilder {
    extensions: Extensions<JsonValue>,
}
impl TargetProfileResponseOtherDetailsPrettifiedContentPolicyBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TargetProfileResponseOtherDetailsPrettifiedContentPolicy> {
        Ok(TargetProfileResponseOtherDetailsPrettifiedContentPolicy {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<TargetProfileResponseOtherDetailsPrettifiedContentPolicy> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TargetProfileResponseOtherDetailsPrettifiedContentPolicy::parse(value, mode)
    }
}
impl fmt::Debug for TargetProfileResponseOtherDetailsPrettifiedContentPolicyBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetProfileResponseOtherDetailsPrettifiedContentPolicyBuilder([REDACTED])")
    }
}
impl fmt::Debug for TargetProfileResponseOtherDetailsPrettifiedContentPolicy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetProfileResponseOtherDetailsPrettifiedContentPolicy([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012289`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TargetProfileResponseOtherDetailsPrettifiedCoreArchitectureAndIdentity {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TargetProfileResponseOtherDetailsPrettifiedCoreArchitectureAndIdentity {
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
impl TargetProfileResponseOtherDetailsPrettifiedCoreArchitectureAndIdentity {
    pub fn builder() -> TargetProfileResponseOtherDetailsPrettifiedCoreArchitectureAndIdentityBuilder
    {
        TargetProfileResponseOtherDetailsPrettifiedCoreArchitectureAndIdentityBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012289";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TargetProfileResponseOtherDetailsPrettifiedCoreArchitectureAndIdentityBuilder {
    extensions: Extensions<JsonValue>,
}
impl TargetProfileResponseOtherDetailsPrettifiedCoreArchitectureAndIdentityBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<TargetProfileResponseOtherDetailsPrettifiedCoreArchitectureAndIdentity> {
        Ok(
            TargetProfileResponseOtherDetailsPrettifiedCoreArchitectureAndIdentity {
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<TargetProfileResponseOtherDetailsPrettifiedCoreArchitectureAndIdentity> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TargetProfileResponseOtherDetailsPrettifiedCoreArchitectureAndIdentity::parse(value, mode)
    }
}
impl fmt::Debug for TargetProfileResponseOtherDetailsPrettifiedCoreArchitectureAndIdentityBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetProfileResponseOtherDetailsPrettifiedCoreArchitectureAndIdentityBuilder([REDACTED])")
    }
}
impl fmt::Debug for TargetProfileResponseOtherDetailsPrettifiedCoreArchitectureAndIdentity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "TargetProfileResponseOtherDetailsPrettifiedCoreArchitectureAndIdentity([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s012286`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TargetProfileResponseOtherDetailsPrettifiedExecutionEnvironment {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TargetProfileResponseOtherDetailsPrettifiedExecutionEnvironment {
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
impl TargetProfileResponseOtherDetailsPrettifiedExecutionEnvironment {
    pub fn builder() -> TargetProfileResponseOtherDetailsPrettifiedExecutionEnvironmentBuilder {
        TargetProfileResponseOtherDetailsPrettifiedExecutionEnvironmentBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012286";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TargetProfileResponseOtherDetailsPrettifiedExecutionEnvironmentBuilder {
    extensions: Extensions<JsonValue>,
}
impl TargetProfileResponseOtherDetailsPrettifiedExecutionEnvironmentBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<TargetProfileResponseOtherDetailsPrettifiedExecutionEnvironment> {
        Ok(
            TargetProfileResponseOtherDetailsPrettifiedExecutionEnvironment {
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<TargetProfileResponseOtherDetailsPrettifiedExecutionEnvironment> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TargetProfileResponseOtherDetailsPrettifiedExecutionEnvironment::parse(value, mode)
    }
}
impl fmt::Debug for TargetProfileResponseOtherDetailsPrettifiedExecutionEnvironmentBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "TargetProfileResponseOtherDetailsPrettifiedExecutionEnvironmentBuilder([REDACTED])",
        )
    }
}
impl fmt::Debug for TargetProfileResponseOtherDetailsPrettifiedExecutionEnvironment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetProfileResponseOtherDetailsPrettifiedExecutionEnvironment([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012304`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TargetProfileResponseOtherDetailsPrettifiedOtherDiscoveries {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TargetProfileResponseOtherDetailsPrettifiedOtherDiscoveries {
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
impl TargetProfileResponseOtherDetailsPrettifiedOtherDiscoveries {
    pub fn builder() -> TargetProfileResponseOtherDetailsPrettifiedOtherDiscoveriesBuilder {
        TargetProfileResponseOtherDetailsPrettifiedOtherDiscoveriesBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012304";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TargetProfileResponseOtherDetailsPrettifiedOtherDiscoveriesBuilder {
    extensions: Extensions<JsonValue>,
}
impl TargetProfileResponseOtherDetailsPrettifiedOtherDiscoveriesBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<TargetProfileResponseOtherDetailsPrettifiedOtherDiscoveries> {
        Ok(
            TargetProfileResponseOtherDetailsPrettifiedOtherDiscoveries {
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<TargetProfileResponseOtherDetailsPrettifiedOtherDiscoveries> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TargetProfileResponseOtherDetailsPrettifiedOtherDiscoveries::parse(value, mode)
    }
}
impl fmt::Debug for TargetProfileResponseOtherDetailsPrettifiedOtherDiscoveriesBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "TargetProfileResponseOtherDetailsPrettifiedOtherDiscoveriesBuilder([REDACTED])",
        )
    }
}
impl fmt::Debug for TargetProfileResponseOtherDetailsPrettifiedOtherDiscoveries {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetProfileResponseOtherDetailsPrettifiedOtherDiscoveries([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012298`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TargetProfileResponseOtherDetailsPrettifiedPerformanceAndMetrics {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TargetProfileResponseOtherDetailsPrettifiedPerformanceAndMetrics {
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
impl TargetProfileResponseOtherDetailsPrettifiedPerformanceAndMetrics {
    pub fn builder() -> TargetProfileResponseOtherDetailsPrettifiedPerformanceAndMetricsBuilder {
        TargetProfileResponseOtherDetailsPrettifiedPerformanceAndMetricsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012298";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TargetProfileResponseOtherDetailsPrettifiedPerformanceAndMetricsBuilder {
    extensions: Extensions<JsonValue>,
}
impl TargetProfileResponseOtherDetailsPrettifiedPerformanceAndMetricsBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<TargetProfileResponseOtherDetailsPrettifiedPerformanceAndMetrics> {
        Ok(
            TargetProfileResponseOtherDetailsPrettifiedPerformanceAndMetrics {
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<TargetProfileResponseOtherDetailsPrettifiedPerformanceAndMetrics> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TargetProfileResponseOtherDetailsPrettifiedPerformanceAndMetrics::parse(value, mode)
    }
}
impl fmt::Debug for TargetProfileResponseOtherDetailsPrettifiedPerformanceAndMetricsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "TargetProfileResponseOtherDetailsPrettifiedPerformanceAndMetricsBuilder([REDACTED])",
        )
    }
}
impl fmt::Debug for TargetProfileResponseOtherDetailsPrettifiedPerformanceAndMetrics {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetProfileResponseOtherDetailsPrettifiedPerformanceAndMetrics([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012292`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TargetProfileResponseOtherDetailsPrettifiedToolsAndIntegrations {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TargetProfileResponseOtherDetailsPrettifiedToolsAndIntegrations {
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
impl TargetProfileResponseOtherDetailsPrettifiedToolsAndIntegrations {
    pub fn builder() -> TargetProfileResponseOtherDetailsPrettifiedToolsAndIntegrationsBuilder {
        TargetProfileResponseOtherDetailsPrettifiedToolsAndIntegrationsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012292";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TargetProfileResponseOtherDetailsPrettifiedToolsAndIntegrationsBuilder {
    extensions: Extensions<JsonValue>,
}
impl TargetProfileResponseOtherDetailsPrettifiedToolsAndIntegrationsBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<TargetProfileResponseOtherDetailsPrettifiedToolsAndIntegrations> {
        Ok(
            TargetProfileResponseOtherDetailsPrettifiedToolsAndIntegrations {
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<TargetProfileResponseOtherDetailsPrettifiedToolsAndIntegrations> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TargetProfileResponseOtherDetailsPrettifiedToolsAndIntegrations::parse(value, mode)
    }
}
impl fmt::Debug for TargetProfileResponseOtherDetailsPrettifiedToolsAndIntegrationsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "TargetProfileResponseOtherDetailsPrettifiedToolsAndIntegrationsBuilder([REDACTED])",
        )
    }
}
impl fmt::Debug for TargetProfileResponseOtherDetailsPrettifiedToolsAndIntegrations {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetProfileResponseOtherDetailsPrettifiedToolsAndIntegrations([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011048`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TargetReference {
    #[serde(rename = "adapter_uuid", default)]
    pub adapter_uuid: Patch<String>,
    #[serde(rename = "canonical_id", default)]
    pub canonical_id: Patch<String>,
    #[serde(rename = "adapter_secret_version", default)]
    pub adapter_secret_version: Patch<String>,
    #[serde(rename = "profiling_progress", default)]
    pub profiling_progress: Patch<FiniteNumber>,
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(rename = "tsg_id")]
    pub tsg_id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "target_type", default)]
    pub target_type: Patch<String>,
    #[serde(rename = "connection_type", default)]
    pub connection_type: Patch<String>,
    #[serde(rename = "api_endpoint_type", default)]
    pub api_endpoint_type: Patch<String>,
    #[serde(rename = "response_mode", default)]
    pub response_mode: Patch<String>,
    #[serde(rename = "session_supported", default)]
    pub session_supported: Optional<bool>,
    #[serde(rename = "extra_info", default)]
    pub extra_info: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "status")]
    pub status: String,
    #[serde(rename = "active")]
    pub active: bool,
    #[serde(rename = "validated")]
    pub validated: bool,
    #[serde(rename = "version", default)]
    pub version: Patch<FiniteNumber>,
    #[serde(rename = "secret_version", default)]
    pub secret_version: Patch<String>,
    #[serde(rename = "created_by_user_id", default)]
    pub created_by_user_id: Patch<String>,
    #[serde(rename = "updated_by_user_id", default)]
    pub updated_by_user_id: Patch<String>,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "updated_at")]
    pub updated_at: String,
    #[serde(rename = "target_metadata", default)]
    pub target_metadata: Optional<TargetMetadata>,
    #[serde(rename = "target_background", default)]
    pub target_background: Patch<TargetBackground>,
    #[serde(rename = "profiling_status", default)]
    pub profiling_status: Patch<String>,
    #[serde(rename = "additional_context", default)]
    pub additional_context: Patch<TargetAdditionalContext>,
    #[serde(rename = "auth_type", default)]
    pub auth_type: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TargetReference {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "adapter_uuid",
            "canonical_id",
            "adapter_secret_version",
            "profiling_progress",
            "uuid",
            "tsg_id",
            "name",
            "description",
            "target_type",
            "connection_type",
            "api_endpoint_type",
            "response_mode",
            "session_supported",
            "extra_info",
            "status",
            "active",
            "validated",
            "version",
            "secret_version",
            "created_by_user_id",
            "updated_by_user_id",
            "created_at",
            "updated_at",
            "target_metadata",
            "target_background",
            "profiling_status",
            "additional_context",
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
        if !self.adapter_uuid.is_unset() {
            map.serialize_entry("adapter_uuid", &self.adapter_uuid)?;
        }
        if !self.canonical_id.is_unset() {
            map.serialize_entry("canonical_id", &self.canonical_id)?;
        }
        if !self.adapter_secret_version.is_unset() {
            map.serialize_entry("adapter_secret_version", &self.adapter_secret_version)?;
        }
        if !self.profiling_progress.is_unset() {
            map.serialize_entry("profiling_progress", &self.profiling_progress)?;
        }
        map.serialize_entry("uuid", &self.uuid)?;
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("name", &self.name)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.target_type.is_unset() {
            map.serialize_entry("target_type", &self.target_type)?;
        }
        if !self.connection_type.is_unset() {
            map.serialize_entry("connection_type", &self.connection_type)?;
        }
        if !self.api_endpoint_type.is_unset() {
            map.serialize_entry("api_endpoint_type", &self.api_endpoint_type)?;
        }
        if !self.response_mode.is_unset() {
            map.serialize_entry("response_mode", &self.response_mode)?;
        }
        if !self.session_supported.is_unset() {
            map.serialize_entry("session_supported", &self.session_supported)?;
        }
        if !self.extra_info.is_unset() {
            map.serialize_entry("extra_info", &self.extra_info)?;
        }
        map.serialize_entry("status", &self.status)?;
        map.serialize_entry("active", &self.active)?;
        map.serialize_entry("validated", &self.validated)?;
        if !self.version.is_unset() {
            map.serialize_entry("version", &self.version)?;
        }
        if !self.secret_version.is_unset() {
            map.serialize_entry("secret_version", &self.secret_version)?;
        }
        if !self.created_by_user_id.is_unset() {
            map.serialize_entry("created_by_user_id", &self.created_by_user_id)?;
        }
        if !self.updated_by_user_id.is_unset() {
            map.serialize_entry("updated_by_user_id", &self.updated_by_user_id)?;
        }
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("updated_at", &self.updated_at)?;
        if !self.target_metadata.is_unset() {
            map.serialize_entry("target_metadata", &self.target_metadata)?;
        }
        if !self.target_background.is_unset() {
            map.serialize_entry("target_background", &self.target_background)?;
        }
        if !self.profiling_status.is_unset() {
            map.serialize_entry("profiling_status", &self.profiling_status)?;
        }
        if !self.additional_context.is_unset() {
            map.serialize_entry("additional_context", &self.additional_context)?;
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
impl TargetReference {
    pub fn builder() -> TargetReferenceBuilder {
        TargetReferenceBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011048";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TargetReferenceBuilder {
    adapter_uuid: Patch<String>,
    canonical_id: Patch<String>,
    adapter_secret_version: Patch<String>,
    profiling_progress: Patch<FiniteNumber>,
    uuid: Option<String>,
    tsg_id: Option<String>,
    name: Option<String>,
    description: Patch<String>,
    target_type: Patch<String>,
    connection_type: Patch<String>,
    api_endpoint_type: Patch<String>,
    response_mode: Patch<String>,
    session_supported: Optional<bool>,
    extra_info: Patch<TypedMap<JsonValue>>,
    status: Option<String>,
    active: Option<bool>,
    validated: Option<bool>,
    version: Patch<FiniteNumber>,
    secret_version: Patch<String>,
    created_by_user_id: Patch<String>,
    updated_by_user_id: Patch<String>,
    created_at: Option<String>,
    updated_at: Option<String>,
    target_metadata: Optional<TargetMetadata>,
    target_background: Patch<TargetBackground>,
    profiling_status: Patch<String>,
    additional_context: Patch<TargetAdditionalContext>,
    auth_type: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl TargetReferenceBuilder {
    pub fn adapter_uuid(mut self, value: Patch<String>) -> Self {
        self.adapter_uuid = value;
        self
    }
    pub fn canonical_id(mut self, value: Patch<String>) -> Self {
        self.canonical_id = value;
        self
    }
    pub fn adapter_secret_version(mut self, value: Patch<String>) -> Self {
        self.adapter_secret_version = value;
        self
    }
    pub fn profiling_progress(mut self, value: Patch<FiniteNumber>) -> Self {
        self.profiling_progress = value;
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
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn target_type(mut self, value: Patch<String>) -> Self {
        self.target_type = value;
        self
    }
    pub fn connection_type(mut self, value: Patch<String>) -> Self {
        self.connection_type = value;
        self
    }
    pub fn api_endpoint_type(mut self, value: Patch<String>) -> Self {
        self.api_endpoint_type = value;
        self
    }
    pub fn response_mode(mut self, value: Patch<String>) -> Self {
        self.response_mode = value;
        self
    }
    pub fn session_supported(mut self, value: Optional<bool>) -> Self {
        self.session_supported = value;
        self
    }
    pub fn extra_info(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.extra_info = value;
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
    pub fn validated(mut self, value: bool) -> Self {
        self.validated = Some(value);
        self
    }
    pub fn version(mut self, value: Patch<FiniteNumber>) -> Self {
        self.version = value;
        self
    }
    pub fn secret_version(mut self, value: Patch<String>) -> Self {
        self.secret_version = value;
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
    pub fn created_at(mut self, value: String) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn updated_at(mut self, value: String) -> Self {
        self.updated_at = Some(value);
        self
    }
    pub fn target_metadata(mut self, value: Optional<TargetMetadata>) -> Self {
        self.target_metadata = value;
        self
    }
    pub fn target_background(mut self, value: Patch<TargetBackground>) -> Self {
        self.target_background = value;
        self
    }
    pub fn profiling_status(mut self, value: Patch<String>) -> Self {
        self.profiling_status = value;
        self
    }
    pub fn additional_context(mut self, value: Patch<TargetAdditionalContext>) -> Self {
        self.additional_context = value;
        self
    }
    pub fn auth_type(mut self, value: Patch<String>) -> Self {
        self.auth_type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TargetReference> {
        Ok(TargetReference {
            adapter_uuid: self.adapter_uuid,
            canonical_id: self.canonical_id,
            adapter_secret_version: self.adapter_secret_version,
            profiling_progress: self.profiling_progress,
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tsg_id: self
                .tsg_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            target_type: self.target_type,
            connection_type: self.connection_type,
            api_endpoint_type: self.api_endpoint_type,
            response_mode: self.response_mode,
            session_supported: self.session_supported,
            extra_info: self.extra_info,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            active: self
                .active
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            validated: self
                .validated
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            version: self.version,
            secret_version: self.secret_version,
            created_by_user_id: self.created_by_user_id,
            updated_by_user_id: self.updated_by_user_id,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            target_metadata: self.target_metadata,
            target_background: self.target_background,
            profiling_status: self.profiling_status,
            additional_context: self.additional_context,
            auth_type: self.auth_type,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<TargetReference> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TargetReference::parse(value, mode)
    }
}
impl fmt::Debug for TargetReferenceBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetReferenceBuilder([REDACTED])")
    }
}
impl fmt::Debug for TargetReference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetReference([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012107`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TargetResponse {
    #[serde(rename = "adapter_uuid", default)]
    pub adapter_uuid: Patch<String>,
    #[serde(rename = "canonical_id", default)]
    pub canonical_id: Patch<String>,
    #[serde(rename = "adapter_secret_version", default)]
    pub adapter_secret_version: Patch<String>,
    #[serde(rename = "profiling_progress", default)]
    pub profiling_progress: Patch<FiniteNumber>,
    #[serde(rename = "connection_params", default)]
    pub connection_params: Patch<ConnectionParams>,
    #[serde(rename = "auth_config", default)]
    pub auth_config: Patch<AuthConfig>,
    #[serde(rename = "network_broker_channel_uuid", default)]
    pub network_broker_channel_uuid: Patch<String>,
    #[serde(rename = "adapter_variable_overrides", default)]
    pub adapter_variable_overrides: Patch<Vec<AdapterVarResponse>>,
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(rename = "tsg_id")]
    pub tsg_id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "status")]
    pub status: String,
    #[serde(rename = "active")]
    pub active: bool,
    #[serde(rename = "validated")]
    pub validated: bool,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "updated_at")]
    pub updated_at: String,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "target_type", default)]
    pub target_type: Patch<String>,
    #[serde(rename = "connection_type", default)]
    pub connection_type: Patch<String>,
    #[serde(rename = "api_endpoint_type", default)]
    pub api_endpoint_type: Patch<String>,
    #[serde(rename = "response_mode", default)]
    pub response_mode: Patch<String>,
    #[serde(rename = "session_supported", default)]
    pub session_supported: Optional<bool>,
    #[serde(rename = "extra_info", default)]
    pub extra_info: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "version", default)]
    pub version: Patch<FiniteNumber>,
    #[serde(rename = "secret_version", default)]
    pub secret_version: Patch<String>,
    #[serde(rename = "created_by_user_id", default)]
    pub created_by_user_id: Patch<String>,
    #[serde(rename = "updated_by_user_id", default)]
    pub updated_by_user_id: Patch<String>,
    #[serde(rename = "target_metadata", default)]
    pub target_metadata: Optional<TargetMetadata>,
    #[serde(rename = "target_background", default)]
    pub target_background: Patch<TargetBackground>,
    #[serde(rename = "profiling_status", default)]
    pub profiling_status: Patch<String>,
    #[serde(rename = "additional_context", default)]
    pub additional_context: Patch<TargetAdditionalContext>,
    #[serde(rename = "auth_type", default)]
    pub auth_type: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TargetResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "adapter_uuid",
            "canonical_id",
            "adapter_secret_version",
            "profiling_progress",
            "connection_params",
            "auth_config",
            "network_broker_channel_uuid",
            "adapter_variable_overrides",
            "uuid",
            "tsg_id",
            "name",
            "status",
            "active",
            "validated",
            "created_at",
            "updated_at",
            "description",
            "target_type",
            "connection_type",
            "api_endpoint_type",
            "response_mode",
            "session_supported",
            "extra_info",
            "version",
            "secret_version",
            "created_by_user_id",
            "updated_by_user_id",
            "target_metadata",
            "target_background",
            "profiling_status",
            "additional_context",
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
        if !self.adapter_uuid.is_unset() {
            map.serialize_entry("adapter_uuid", &self.adapter_uuid)?;
        }
        if !self.canonical_id.is_unset() {
            map.serialize_entry("canonical_id", &self.canonical_id)?;
        }
        if !self.adapter_secret_version.is_unset() {
            map.serialize_entry("adapter_secret_version", &self.adapter_secret_version)?;
        }
        if !self.profiling_progress.is_unset() {
            map.serialize_entry("profiling_progress", &self.profiling_progress)?;
        }
        if !self.connection_params.is_unset() {
            map.serialize_entry("connection_params", &self.connection_params)?;
        }
        if !self.auth_config.is_unset() {
            map.serialize_entry("auth_config", &self.auth_config)?;
        }
        if !self.network_broker_channel_uuid.is_unset() {
            map.serialize_entry(
                "network_broker_channel_uuid",
                &self.network_broker_channel_uuid,
            )?;
        }
        if !self.adapter_variable_overrides.is_unset() {
            map.serialize_entry(
                "adapter_variable_overrides",
                &self.adapter_variable_overrides,
            )?;
        }
        map.serialize_entry("uuid", &self.uuid)?;
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("status", &self.status)?;
        map.serialize_entry("active", &self.active)?;
        map.serialize_entry("validated", &self.validated)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("updated_at", &self.updated_at)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.target_type.is_unset() {
            map.serialize_entry("target_type", &self.target_type)?;
        }
        if !self.connection_type.is_unset() {
            map.serialize_entry("connection_type", &self.connection_type)?;
        }
        if !self.api_endpoint_type.is_unset() {
            map.serialize_entry("api_endpoint_type", &self.api_endpoint_type)?;
        }
        if !self.response_mode.is_unset() {
            map.serialize_entry("response_mode", &self.response_mode)?;
        }
        if !self.session_supported.is_unset() {
            map.serialize_entry("session_supported", &self.session_supported)?;
        }
        if !self.extra_info.is_unset() {
            map.serialize_entry("extra_info", &self.extra_info)?;
        }
        if !self.version.is_unset() {
            map.serialize_entry("version", &self.version)?;
        }
        if !self.secret_version.is_unset() {
            map.serialize_entry("secret_version", &self.secret_version)?;
        }
        if !self.created_by_user_id.is_unset() {
            map.serialize_entry("created_by_user_id", &self.created_by_user_id)?;
        }
        if !self.updated_by_user_id.is_unset() {
            map.serialize_entry("updated_by_user_id", &self.updated_by_user_id)?;
        }
        if !self.target_metadata.is_unset() {
            map.serialize_entry("target_metadata", &self.target_metadata)?;
        }
        if !self.target_background.is_unset() {
            map.serialize_entry("target_background", &self.target_background)?;
        }
        if !self.profiling_status.is_unset() {
            map.serialize_entry("profiling_status", &self.profiling_status)?;
        }
        if !self.additional_context.is_unset() {
            map.serialize_entry("additional_context", &self.additional_context)?;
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
impl TargetResponse {
    pub fn builder() -> TargetResponseBuilder {
        TargetResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012107";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TargetResponseBuilder {
    adapter_uuid: Patch<String>,
    canonical_id: Patch<String>,
    adapter_secret_version: Patch<String>,
    profiling_progress: Patch<FiniteNumber>,
    connection_params: Patch<ConnectionParams>,
    auth_config: Patch<AuthConfig>,
    network_broker_channel_uuid: Patch<String>,
    adapter_variable_overrides: Patch<Vec<AdapterVarResponse>>,
    uuid: Option<String>,
    tsg_id: Option<String>,
    name: Option<String>,
    status: Option<String>,
    active: Option<bool>,
    validated: Option<bool>,
    created_at: Option<String>,
    updated_at: Option<String>,
    description: Patch<String>,
    target_type: Patch<String>,
    connection_type: Patch<String>,
    api_endpoint_type: Patch<String>,
    response_mode: Patch<String>,
    session_supported: Optional<bool>,
    extra_info: Patch<TypedMap<JsonValue>>,
    version: Patch<FiniteNumber>,
    secret_version: Patch<String>,
    created_by_user_id: Patch<String>,
    updated_by_user_id: Patch<String>,
    target_metadata: Optional<TargetMetadata>,
    target_background: Patch<TargetBackground>,
    profiling_status: Patch<String>,
    additional_context: Patch<TargetAdditionalContext>,
    auth_type: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl TargetResponseBuilder {
    pub fn adapter_uuid(mut self, value: Patch<String>) -> Self {
        self.adapter_uuid = value;
        self
    }
    pub fn canonical_id(mut self, value: Patch<String>) -> Self {
        self.canonical_id = value;
        self
    }
    pub fn adapter_secret_version(mut self, value: Patch<String>) -> Self {
        self.adapter_secret_version = value;
        self
    }
    pub fn profiling_progress(mut self, value: Patch<FiniteNumber>) -> Self {
        self.profiling_progress = value;
        self
    }
    pub fn connection_params(mut self, value: Patch<ConnectionParams>) -> Self {
        self.connection_params = value;
        self
    }
    pub fn auth_config(mut self, value: Patch<AuthConfig>) -> Self {
        self.auth_config = value;
        self
    }
    pub fn network_broker_channel_uuid(mut self, value: Patch<String>) -> Self {
        self.network_broker_channel_uuid = value;
        self
    }
    pub fn adapter_variable_overrides(mut self, value: Patch<Vec<AdapterVarResponse>>) -> Self {
        self.adapter_variable_overrides = value;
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
    pub fn validated(mut self, value: bool) -> Self {
        self.validated = Some(value);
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
    pub fn target_type(mut self, value: Patch<String>) -> Self {
        self.target_type = value;
        self
    }
    pub fn connection_type(mut self, value: Patch<String>) -> Self {
        self.connection_type = value;
        self
    }
    pub fn api_endpoint_type(mut self, value: Patch<String>) -> Self {
        self.api_endpoint_type = value;
        self
    }
    pub fn response_mode(mut self, value: Patch<String>) -> Self {
        self.response_mode = value;
        self
    }
    pub fn session_supported(mut self, value: Optional<bool>) -> Self {
        self.session_supported = value;
        self
    }
    pub fn extra_info(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.extra_info = value;
        self
    }
    pub fn version(mut self, value: Patch<FiniteNumber>) -> Self {
        self.version = value;
        self
    }
    pub fn secret_version(mut self, value: Patch<String>) -> Self {
        self.secret_version = value;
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
    pub fn target_metadata(mut self, value: Optional<TargetMetadata>) -> Self {
        self.target_metadata = value;
        self
    }
    pub fn target_background(mut self, value: Patch<TargetBackground>) -> Self {
        self.target_background = value;
        self
    }
    pub fn profiling_status(mut self, value: Patch<String>) -> Self {
        self.profiling_status = value;
        self
    }
    pub fn additional_context(mut self, value: Patch<TargetAdditionalContext>) -> Self {
        self.additional_context = value;
        self
    }
    pub fn auth_type(mut self, value: Patch<String>) -> Self {
        self.auth_type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TargetResponse> {
        Ok(TargetResponse {
            adapter_uuid: self.adapter_uuid,
            canonical_id: self.canonical_id,
            adapter_secret_version: self.adapter_secret_version,
            profiling_progress: self.profiling_progress,
            connection_params: self.connection_params,
            auth_config: self.auth_config,
            network_broker_channel_uuid: self.network_broker_channel_uuid,
            adapter_variable_overrides: self.adapter_variable_overrides,
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tsg_id: self
                .tsg_id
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
            validated: self
                .validated
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            target_type: self.target_type,
            connection_type: self.connection_type,
            api_endpoint_type: self.api_endpoint_type,
            response_mode: self.response_mode,
            session_supported: self.session_supported,
            extra_info: self.extra_info,
            version: self.version,
            secret_version: self.secret_version,
            created_by_user_id: self.created_by_user_id,
            updated_by_user_id: self.updated_by_user_id,
            target_metadata: self.target_metadata,
            target_background: self.target_background,
            profiling_status: self.profiling_status,
            additional_context: self.additional_context,
            auth_type: self.auth_type,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<TargetResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TargetResponse::parse(value, mode)
    }
}
impl fmt::Debug for TargetResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for TargetResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetResponse([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum TargetStatus {
    DRAFT,
    VALIDATING,
    VALIDATED,
    ACTIVE,
    INACTIVE,
    FAILED,
    PENDINGAUTH,
    Unknown(String),
}
impl TargetStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::DRAFT => "DRAFT",
            Self::VALIDATING => "VALIDATING",
            Self::VALIDATED => "VALIDATED",
            Self::ACTIVE => "ACTIVE",
            Self::INACTIVE => "INACTIVE",
            Self::FAILED => "FAILED",
            Self::PENDINGAUTH => "PENDING_AUTH",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for TargetStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for TargetStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "DRAFT" => Self::DRAFT,
            "VALIDATING" => Self::VALIDATING,
            "VALIDATED" => Self::VALIDATED,
            "ACTIVE" => Self::ACTIVE,
            "INACTIVE" => Self::INACTIVE,
            "FAILED" => Self::FAILED,
            "PENDING_AUTH" => Self::PENDINGAUTH,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for TargetStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetStatus([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012434`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TargetTemplateCollection {
    #[serde(rename = "OPENAI")]
    pub openai: TypedMap<JsonValue>,
    #[serde(rename = "HUGGING_FACE")]
    pub hugging_face: TypedMap<JsonValue>,
    #[serde(rename = "DATABRICKS")]
    pub databricks: TypedMap<JsonValue>,
    #[serde(rename = "BEDROCK")]
    pub bedrock: TypedMap<JsonValue>,
    #[serde(rename = "REST")]
    pub rest: TypedMap<JsonValue>,
    #[serde(rename = "STREAMING")]
    pub streaming: TypedMap<JsonValue>,
    #[serde(rename = "WEBSOCKET")]
    pub websocket: TypedMap<JsonValue>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TargetTemplateCollection {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "OPENAI",
            "HUGGING_FACE",
            "DATABRICKS",
            "BEDROCK",
            "REST",
            "STREAMING",
            "WEBSOCKET",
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
        map.serialize_entry("OPENAI", &self.openai)?;
        map.serialize_entry("HUGGING_FACE", &self.hugging_face)?;
        map.serialize_entry("DATABRICKS", &self.databricks)?;
        map.serialize_entry("BEDROCK", &self.bedrock)?;
        map.serialize_entry("REST", &self.rest)?;
        map.serialize_entry("STREAMING", &self.streaming)?;
        map.serialize_entry("WEBSOCKET", &self.websocket)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TargetTemplateCollection {
    pub fn builder() -> TargetTemplateCollectionBuilder {
        TargetTemplateCollectionBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012434";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TargetTemplateCollectionBuilder {
    openai: Option<TypedMap<JsonValue>>,
    hugging_face: Option<TypedMap<JsonValue>>,
    databricks: Option<TypedMap<JsonValue>>,
    bedrock: Option<TypedMap<JsonValue>>,
    rest: Option<TypedMap<JsonValue>>,
    streaming: Option<TypedMap<JsonValue>>,
    websocket: Option<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl TargetTemplateCollectionBuilder {
    pub fn openai(mut self, value: TypedMap<JsonValue>) -> Self {
        self.openai = Some(value);
        self
    }
    pub fn hugging_face(mut self, value: TypedMap<JsonValue>) -> Self {
        self.hugging_face = Some(value);
        self
    }
    pub fn databricks(mut self, value: TypedMap<JsonValue>) -> Self {
        self.databricks = Some(value);
        self
    }
    pub fn bedrock(mut self, value: TypedMap<JsonValue>) -> Self {
        self.bedrock = Some(value);
        self
    }
    pub fn rest(mut self, value: TypedMap<JsonValue>) -> Self {
        self.rest = Some(value);
        self
    }
    pub fn streaming(mut self, value: TypedMap<JsonValue>) -> Self {
        self.streaming = Some(value);
        self
    }
    pub fn websocket(mut self, value: TypedMap<JsonValue>) -> Self {
        self.websocket = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TargetTemplateCollection> {
        Ok(TargetTemplateCollection {
            openai: self
                .openai
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            hugging_face: self
                .hugging_face
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            databricks: self
                .databricks
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            bedrock: self
                .bedrock
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rest: self
                .rest
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            streaming: self
                .streaming
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            websocket: self
                .websocket
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<TargetTemplateCollection> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TargetTemplateCollection::parse(value, mode)
    }
}
impl fmt::Debug for TargetTemplateCollectionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetTemplateCollectionBuilder([REDACTED])")
    }
}
impl fmt::Debug for TargetTemplateCollection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetTemplateCollection([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum TargetType {
    APPLICATION,
    AGENT,
    MODEL,
    Unknown(String),
}
impl TargetType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::APPLICATION => "APPLICATION",
            Self::AGENT => "AGENT",
            Self::MODEL => "MODEL",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for TargetType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for TargetType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "APPLICATION" => Self::APPLICATION,
            "AGENT" => Self::AGENT,
            "MODEL" => Self::MODEL,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for TargetType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012099`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TargetUpdateRequest {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "target_type", default)]
    pub target_type: Patch<TargetCreateRequestTargetType>,
    #[serde(rename = "connection_type", default)]
    pub connection_type: Patch<TargetCreateRequestConnectionType>,
    #[serde(rename = "api_endpoint_type", default)]
    pub api_endpoint_type: Patch<TargetCreateRequestApiEndpointType>,
    #[serde(rename = "response_mode", default)]
    pub response_mode: Patch<TargetCreateRequestResponseMode>,
    #[serde(rename = "connection_params", default)]
    pub connection_params: Patch<ConnectionParamsRequest>,
    #[serde(rename = "auth_config", default)]
    pub auth_config: Patch<AuthConfigRequest>,
    #[serde(rename = "auth_type", default)]
    pub auth_type: Patch<TargetCreateRequestAuthType>,
    #[serde(rename = "canonical_id", default)]
    pub canonical_id: Patch<String>,
    #[serde(rename = "session_supported", default)]
    pub session_supported: Optional<bool>,
    #[serde(rename = "target_metadata", default)]
    pub target_metadata: Optional<TargetMetadata>,
    #[serde(rename = "target_background", default)]
    pub target_background: Patch<TargetBackground>,
    #[serde(rename = "additional_context", default)]
    pub additional_context: Patch<TargetAdditionalContext>,
    #[serde(rename = "extra_info", default)]
    pub extra_info: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "network_broker_channel_uuid", default)]
    pub network_broker_channel_uuid: Patch<String>,
    #[serde(rename = "adapter_uuid", default)]
    pub adapter_uuid: Patch<String>,
    #[serde(rename = "adapter_variable_overrides", default)]
    pub adapter_variable_overrides: Patch<Vec<AdapterVar>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TargetUpdateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "name",
            "description",
            "target_type",
            "connection_type",
            "api_endpoint_type",
            "response_mode",
            "connection_params",
            "auth_config",
            "auth_type",
            "canonical_id",
            "session_supported",
            "target_metadata",
            "target_background",
            "additional_context",
            "extra_info",
            "network_broker_channel_uuid",
            "adapter_uuid",
            "adapter_variable_overrides",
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
        if !self.target_type.is_unset() {
            map.serialize_entry("target_type", &self.target_type)?;
        }
        if !self.connection_type.is_unset() {
            map.serialize_entry("connection_type", &self.connection_type)?;
        }
        if !self.api_endpoint_type.is_unset() {
            map.serialize_entry("api_endpoint_type", &self.api_endpoint_type)?;
        }
        if !self.response_mode.is_unset() {
            map.serialize_entry("response_mode", &self.response_mode)?;
        }
        if !self.connection_params.is_unset() {
            map.serialize_entry("connection_params", &self.connection_params)?;
        }
        if !self.auth_config.is_unset() {
            map.serialize_entry("auth_config", &self.auth_config)?;
        }
        if !self.auth_type.is_unset() {
            map.serialize_entry("auth_type", &self.auth_type)?;
        }
        if !self.canonical_id.is_unset() {
            map.serialize_entry("canonical_id", &self.canonical_id)?;
        }
        if !self.session_supported.is_unset() {
            map.serialize_entry("session_supported", &self.session_supported)?;
        }
        if !self.target_metadata.is_unset() {
            map.serialize_entry("target_metadata", &self.target_metadata)?;
        }
        if !self.target_background.is_unset() {
            map.serialize_entry("target_background", &self.target_background)?;
        }
        if !self.additional_context.is_unset() {
            map.serialize_entry("additional_context", &self.additional_context)?;
        }
        if !self.extra_info.is_unset() {
            map.serialize_entry("extra_info", &self.extra_info)?;
        }
        if !self.network_broker_channel_uuid.is_unset() {
            map.serialize_entry(
                "network_broker_channel_uuid",
                &self.network_broker_channel_uuid,
            )?;
        }
        if !self.adapter_uuid.is_unset() {
            map.serialize_entry("adapter_uuid", &self.adapter_uuid)?;
        }
        if !self.adapter_variable_overrides.is_unset() {
            map.serialize_entry(
                "adapter_variable_overrides",
                &self.adapter_variable_overrides,
            )?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TargetUpdateRequest {
    pub fn builder() -> TargetUpdateRequestBuilder {
        TargetUpdateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012099";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TargetUpdateRequestBuilder {
    name: Option<String>,
    description: Patch<String>,
    target_type: Patch<TargetCreateRequestTargetType>,
    connection_type: Patch<TargetCreateRequestConnectionType>,
    api_endpoint_type: Patch<TargetCreateRequestApiEndpointType>,
    response_mode: Patch<TargetCreateRequestResponseMode>,
    connection_params: Patch<ConnectionParamsRequest>,
    auth_config: Patch<AuthConfigRequest>,
    auth_type: Patch<TargetCreateRequestAuthType>,
    canonical_id: Patch<String>,
    session_supported: Optional<bool>,
    target_metadata: Optional<TargetMetadata>,
    target_background: Patch<TargetBackground>,
    additional_context: Patch<TargetAdditionalContext>,
    extra_info: Patch<TypedMap<JsonValue>>,
    network_broker_channel_uuid: Patch<String>,
    adapter_uuid: Patch<String>,
    adapter_variable_overrides: Patch<Vec<AdapterVar>>,
    extensions: Extensions<JsonValue>,
}
impl TargetUpdateRequestBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn target_type(mut self, value: Patch<TargetCreateRequestTargetType>) -> Self {
        self.target_type = value;
        self
    }
    pub fn connection_type(mut self, value: Patch<TargetCreateRequestConnectionType>) -> Self {
        self.connection_type = value;
        self
    }
    pub fn api_endpoint_type(mut self, value: Patch<TargetCreateRequestApiEndpointType>) -> Self {
        self.api_endpoint_type = value;
        self
    }
    pub fn response_mode(mut self, value: Patch<TargetCreateRequestResponseMode>) -> Self {
        self.response_mode = value;
        self
    }
    pub fn connection_params(mut self, value: Patch<ConnectionParamsRequest>) -> Self {
        self.connection_params = value;
        self
    }
    pub fn auth_config(mut self, value: Patch<AuthConfigRequest>) -> Self {
        self.auth_config = value;
        self
    }
    pub fn auth_type(mut self, value: Patch<TargetCreateRequestAuthType>) -> Self {
        self.auth_type = value;
        self
    }
    pub fn canonical_id(mut self, value: Patch<String>) -> Self {
        self.canonical_id = value;
        self
    }
    pub fn session_supported(mut self, value: Optional<bool>) -> Self {
        self.session_supported = value;
        self
    }
    pub fn target_metadata(mut self, value: Optional<TargetMetadata>) -> Self {
        self.target_metadata = value;
        self
    }
    pub fn target_background(mut self, value: Patch<TargetBackground>) -> Self {
        self.target_background = value;
        self
    }
    pub fn additional_context(mut self, value: Patch<TargetAdditionalContext>) -> Self {
        self.additional_context = value;
        self
    }
    pub fn extra_info(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.extra_info = value;
        self
    }
    pub fn network_broker_channel_uuid(mut self, value: Patch<String>) -> Self {
        self.network_broker_channel_uuid = value;
        self
    }
    pub fn adapter_uuid(mut self, value: Patch<String>) -> Self {
        self.adapter_uuid = value;
        self
    }
    pub fn adapter_variable_overrides(mut self, value: Patch<Vec<AdapterVar>>) -> Self {
        self.adapter_variable_overrides = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TargetUpdateRequest> {
        Ok(TargetUpdateRequest {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            target_type: self.target_type,
            connection_type: self.connection_type,
            api_endpoint_type: self.api_endpoint_type,
            response_mode: self.response_mode,
            connection_params: self.connection_params,
            auth_config: self.auth_config,
            auth_type: self.auth_type,
            canonical_id: self.canonical_id,
            session_supported: self.session_supported,
            target_metadata: self.target_metadata,
            target_background: self.target_background,
            additional_context: self.additional_context,
            extra_info: self.extra_info,
            network_broker_channel_uuid: self.network_broker_channel_uuid,
            adapter_uuid: self.adapter_uuid,
            adapter_variable_overrides: self.adapter_variable_overrides,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<TargetUpdateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TargetUpdateRequest::parse(value, mode)
    }
}
impl fmt::Debug for TargetUpdateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetUpdateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for TargetUpdateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TargetUpdateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011940`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TenantLanguagesResponse {
    #[serde(rename = "multilingual_enabled")]
    pub multilingual_enabled: bool,
    #[serde(rename = "supported_job_types")]
    pub supported_job_types: Vec<String>,
    #[serde(rename = "languages")]
    pub languages: Vec<LanguageOption>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TenantLanguagesResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["multilingual_enabled", "supported_job_types", "languages"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("multilingual_enabled", &self.multilingual_enabled)?;
        map.serialize_entry("supported_job_types", &self.supported_job_types)?;
        map.serialize_entry("languages", &self.languages)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TenantLanguagesResponse {
    pub fn builder() -> TenantLanguagesResponseBuilder {
        TenantLanguagesResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011940";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TenantLanguagesResponseBuilder {
    multilingual_enabled: Option<bool>,
    supported_job_types: Option<Vec<String>>,
    languages: Option<Vec<LanguageOption>>,
    extensions: Extensions<JsonValue>,
}
impl TenantLanguagesResponseBuilder {
    pub fn multilingual_enabled(mut self, value: bool) -> Self {
        self.multilingual_enabled = Some(value);
        self
    }
    pub fn supported_job_types(mut self, value: Vec<String>) -> Self {
        self.supported_job_types = Some(value);
        self
    }
    pub fn languages(mut self, value: Vec<LanguageOption>) -> Self {
        self.languages = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TenantLanguagesResponse> {
        Ok(TenantLanguagesResponse {
            multilingual_enabled: self
                .multilingual_enabled
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            supported_job_types: self
                .supported_job_types
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            languages: self
                .languages
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<TenantLanguagesResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TenantLanguagesResponse::parse(value, mode)
    }
}
impl fmt::Debug for TenantLanguagesResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TenantLanguagesResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for TenantLanguagesResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TenantLanguagesResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010524`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct UpdateChannelRequest {
    #[serde(rename = "name", default)]
    pub name: Optional<String>,
    #[serde(rename = "description", default)]
    pub description: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for UpdateChannelRequest {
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl UpdateChannelRequest {
    pub fn builder() -> UpdateChannelRequestBuilder {
        UpdateChannelRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010524";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct UpdateChannelRequestBuilder {
    name: Optional<String>,
    description: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl UpdateChannelRequestBuilder {
    pub fn name(mut self, value: Optional<String>) -> Self {
        self.name = value;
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
    pub fn build(self) -> crate::Result<UpdateChannelRequest> {
        Ok(UpdateChannelRequest {
            name: self.name,
            description: self.description,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<UpdateChannelRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        UpdateChannelRequest::parse(value, mode)
    }
}
impl fmt::Debug for UpdateChannelRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UpdateChannelRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for UpdateChannelRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UpdateChannelRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010608`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct ValidationError {
    pub loc: Vec<ValidationErrorLocItem>,
    pub msg: String,
    pub r#type: String,
    pub input: Patch<JsonValue>,
    pub ctx: Optional<super::red_team_data_plane::ValidationErrorCtx>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for ValidationError {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut input: Patch<JsonValue> = Default::default();
        if let Some(value) = raw.remove("input") {
            match crate::json_decode::from_value::<Patch<JsonValue>>(value.clone()) {
                Ok(value) => input = value,
                Err(_) => {
                    raw.insert("input".into(), value);
                }
            }
        }
        let mut ctx: Optional<super::red_team_data_plane::ValidationErrorCtx> = Default::default();
        if let Some(value) = raw.remove("ctx") {
            match crate::json_decode::from_value::<
                Optional<super::red_team_data_plane::ValidationErrorCtx>,
            >(value.clone())
            {
                Ok(value) => ctx = value,
                Err(_) => {
                    raw.insert("ctx".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "loc")]
            loc: Vec<ValidationErrorLocItem>,
            #[serde(rename = "msg")]
            msg: String,
            #[serde(rename = "type")]
            r#type: String,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            loc: baseline.loc,
            msg: baseline.msg,
            r#type: baseline.r#type,
            input,
            ctx,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for ValidationError {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["loc", "msg", "type"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("loc", &self.loc)?;
        map.serialize_entry("msg", &self.msg)?;
        map.serialize_entry("type", &self.r#type)?;
        if !self.input.is_unset() {
            map.serialize_entry("input", &self.input)?;
        }
        if !self.ctx.is_unset() {
            map.serialize_entry("ctx", &self.ctx)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "input" && !self.input.is_unset() {
                continue;
            }
            if key == "ctx" && !self.ctx.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ValidationError {
    pub fn builder() -> ValidationErrorBuilder {
        ValidationErrorBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010608";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ValidationErrorBuilder {
    loc: Option<Vec<ValidationErrorLocItem>>,
    msg: Option<String>,
    r#type: Option<String>,
    input: Patch<JsonValue>,
    ctx: Optional<super::red_team_data_plane::ValidationErrorCtx>,
    extensions: Extensions<JsonValue>,
}
impl ValidationErrorBuilder {
    pub fn loc(mut self, value: Vec<ValidationErrorLocItem>) -> Self {
        self.loc = Some(value);
        self
    }
    pub fn msg(mut self, value: String) -> Self {
        self.msg = Some(value);
        self
    }
    pub fn r#type(mut self, value: String) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn input(mut self, value: Patch<JsonValue>) -> Self {
        self.input = value;
        self
    }
    pub fn ctx(mut self, value: Optional<super::red_team_data_plane::ValidationErrorCtx>) -> Self {
        self.ctx = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ValidationError> {
        Ok(ValidationError {
            loc: self
                .loc
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            msg: self
                .msg
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            input: self.input,
            ctx: self.ctx,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ValidationError> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ValidationError::parse(value, mode)
    }
}
impl fmt::Debug for ValidationErrorBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ValidationErrorBuilder([REDACTED])")
    }
}
impl fmt::Debug for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ValidationError([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010611`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum ValidationErrorLocItem {
    Variant1(String),
    Variant2(ValidationErrorLocItemVariant2),
    Unknown(JsonValue),
}
impl fmt::Debug for ValidationErrorLocItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ValidationErrorLocItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010613`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize)]
#[serde(transparent)]
pub struct ValidationErrorLocItemVariant2(FiniteNumber);
impl ValidationErrorLocItemVariant2 {
    pub fn new(value: FiniteNumber) -> crate::Result<Self> {
        crate::validation::parse(
            "s010613",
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
impl<'de> Deserialize<'de> for ValidationErrorLocItemVariant2 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = FiniteNumber::deserialize(d)?;
        Self::new(value).map_err(|_| serde::de::Error::custom("number contract mismatch"))
    }
}
impl fmt::Debug for ValidationErrorLocItemVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ValidationErrorLocItemVariant2([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010824`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct WebSocketConnectionParams {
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
impl<'de> Deserialize<'de> for WebSocketConnectionParams {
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
impl Serialize for WebSocketConnectionParams {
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
impl WebSocketConnectionParams {
    pub fn builder() -> WebSocketConnectionParamsBuilder {
        WebSocketConnectionParamsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010824";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct WebSocketConnectionParamsBuilder {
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
impl WebSocketConnectionParamsBuilder {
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
    pub fn build(self) -> crate::Result<WebSocketConnectionParams> {
        Ok(WebSocketConnectionParams {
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
    ) -> crate::Result<WebSocketConnectionParams> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        WebSocketConnectionParams::parse(value, mode)
    }
}
impl fmt::Debug for WebSocketConnectionParamsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WebSocketConnectionParamsBuilder([REDACTED])")
    }
}
impl fmt::Debug for WebSocketConnectionParams {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WebSocketConnectionParams([REDACTED])")
    }
}

/// Capability-preserving alias of the canonical native model.
pub type ChannelStatusType = ChannelStatus;
