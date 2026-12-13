//! Generated native models. Regenerate with tools/generate_models.py.
#![allow(clippy::large_enum_variant)]
#![allow(unused_imports)]
use super::support::*;
use super::*;
use crate::data::{FiniteNumber, JsonObject, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract for frozen schema `s004158`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceFileSearchToolCallStatus {
    InProgress,
    Searching,
    Completed,
    Incomplete,
    Failed,
    Unknown(String),
}
impl GatewayInferenceFileSearchToolCallStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::InProgress => "in_progress",
            Self::Searching => "searching",
            Self::Completed => "completed",
            Self::Incomplete => "incomplete",
            Self::Failed => "failed",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceFileSearchToolCallStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceFileSearchToolCallStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "in_progress" => Self::InProgress,
            "searching" => Self::Searching,
            "completed" => Self::Completed,
            "incomplete" => Self::Incomplete,
            "failed" => Self::Failed,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceFileSearchToolCallStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFileSearchToolCallStatus([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004157`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceFileSearchToolCallType {
    FileSearchCall,
}
impl GatewayInferenceFileSearchToolCallType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::FileSearchCall => "file_search_call",
        }
    }
}
impl Serialize for GatewayInferenceFileSearchToolCallType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceFileSearchToolCallType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "file_search_call" => Ok(Self::FileSearchCall),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceFileSearchToolCallType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFileSearchToolCallType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003957`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceFileSearchToolFilters {
    Variant1(GatewayInferenceComparisonFilter),
    Variant2(GatewayInferenceCompoundFilter),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceFileSearchToolFilters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFileSearchToolFilters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003984`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceFileSearchToolRankingOptions {
    #[serde(rename = "ranker", default)]
    pub ranker: Optional<GatewayInferenceFileSearchToolRankingOptionsRanker>,
    #[serde(rename = "score_threshold", default)]
    pub score_threshold: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceFileSearchToolRankingOptions {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["ranker", "score_threshold"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.ranker.is_unset() {
            map.serialize_entry("ranker", &self.ranker)?;
        }
        if !self.score_threshold.is_unset() {
            map.serialize_entry("score_threshold", &self.score_threshold)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceFileSearchToolRankingOptions {
    pub fn builder() -> GatewayInferenceFileSearchToolRankingOptionsBuilder {
        GatewayInferenceFileSearchToolRankingOptionsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003984";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceFileSearchToolRankingOptionsBuilder {
    ranker: Optional<GatewayInferenceFileSearchToolRankingOptionsRanker>,
    score_threshold: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceFileSearchToolRankingOptionsBuilder {
    pub fn ranker(
        mut self,
        value: Optional<GatewayInferenceFileSearchToolRankingOptionsRanker>,
    ) -> Self {
        self.ranker = value;
        self
    }
    pub fn score_threshold(mut self, value: Optional<FiniteNumber>) -> Self {
        self.score_threshold = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceFileSearchToolRankingOptions> {
        Ok(GatewayInferenceFileSearchToolRankingOptions {
            ranker: self.ranker,
            score_threshold: self.score_threshold,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceFileSearchToolRankingOptions> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceFileSearchToolRankingOptions::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceFileSearchToolRankingOptionsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFileSearchToolRankingOptionsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceFileSearchToolRankingOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFileSearchToolRankingOptions([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003987`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceFileSearchToolRankingOptionsRanker {
    Auto,
    Default20241115,
    Unknown(String),
}
impl GatewayInferenceFileSearchToolRankingOptionsRanker {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Auto => "auto",
            Self::Default20241115 => "default-2024-11-15",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceFileSearchToolRankingOptionsRanker {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceFileSearchToolRankingOptionsRanker {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "auto" => Self::Auto,
            "default-2024-11-15" => Self::Default20241115,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceFileSearchToolRankingOptionsRanker {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFileSearchToolRankingOptionsRanker([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003951`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceFileSearchToolType {
    FileSearch,
}
impl GatewayInferenceFileSearchToolType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::FileSearch => "file_search",
        }
    }
}
impl Serialize for GatewayInferenceFileSearchToolType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceFileSearchToolType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "file_search" => Ok(Self::FileSearch),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceFileSearchToolType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFileSearchToolType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005069`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceFineTuningIntegration {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceFineTuningIntegrationType,
    #[serde(rename = "wandb")]
    pub wandb: GatewayInferenceFineTuningIntegrationWandb,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceFineTuningIntegration {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "wandb"];
        if self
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
        map.serialize_entry("wandb", &self.wandb)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceFineTuningIntegration {
    pub fn builder() -> GatewayInferenceFineTuningIntegrationBuilder {
        GatewayInferenceFineTuningIntegrationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005069";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceFineTuningIntegrationBuilder {
    r#type: Option<GatewayInferenceFineTuningIntegrationType>,
    wandb: Option<GatewayInferenceFineTuningIntegrationWandb>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceFineTuningIntegrationBuilder {
    pub fn r#type(mut self, value: GatewayInferenceFineTuningIntegrationType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn wandb(mut self, value: GatewayInferenceFineTuningIntegrationWandb) -> Self {
        self.wandb = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceFineTuningIntegration> {
        Ok(GatewayInferenceFineTuningIntegration {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            wandb: self
                .wandb
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceFineTuningIntegration> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceFineTuningIntegration::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceFineTuningIntegrationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFineTuningIntegrationBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceFineTuningIntegration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFineTuningIntegration([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005072`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceFineTuningIntegrationType {
    Wandb,
}
impl GatewayInferenceFineTuningIntegrationType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Wandb => "wandb",
        }
    }
}
impl Serialize for GatewayInferenceFineTuningIntegrationType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceFineTuningIntegrationType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "wandb" => Ok(Self::Wandb),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceFineTuningIntegrationType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFineTuningIntegrationType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005073`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceFineTuningIntegrationWandb {
    #[serde(rename = "project")]
    pub project: String,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "entity", default)]
    pub entity: Patch<String>,
    #[serde(rename = "tags", default)]
    pub tags: Optional<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceFineTuningIntegrationWandb {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["project", "name", "entity", "tags"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("project", &self.project)?;
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.entity.is_unset() {
            map.serialize_entry("entity", &self.entity)?;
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
impl GatewayInferenceFineTuningIntegrationWandb {
    pub fn builder() -> GatewayInferenceFineTuningIntegrationWandbBuilder {
        GatewayInferenceFineTuningIntegrationWandbBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005073";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceFineTuningIntegrationWandbBuilder {
    project: Option<String>,
    name: Patch<String>,
    entity: Patch<String>,
    tags: Optional<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceFineTuningIntegrationWandbBuilder {
    pub fn project(mut self, value: String) -> Self {
        self.project = Some(value);
        self
    }
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn entity(mut self, value: Patch<String>) -> Self {
        self.entity = value;
        self
    }
    pub fn tags(mut self, value: Optional<Vec<String>>) -> Self {
        self.tags = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceFineTuningIntegrationWandb> {
        Ok(GatewayInferenceFineTuningIntegrationWandb {
            project: self
                .project
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self.name,
            entity: self.entity,
            tags: self.tags,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceFineTuningIntegrationWandb> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceFineTuningIntegrationWandb::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceFineTuningIntegrationWandbBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFineTuningIntegrationWandbBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceFineTuningIntegrationWandb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFineTuningIntegrationWandb([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005028`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceFineTuningJob {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "created_at")]
    pub created_at: FiniteNumber,
    #[serde(rename = "error")]
    pub error: Nullable<GatewayInferenceFineTuningJobError>,
    #[serde(rename = "fine_tuned_model")]
    pub fine_tuned_model: Nullable<String>,
    #[serde(rename = "finished_at")]
    pub finished_at: Nullable<FiniteNumber>,
    #[serde(rename = "hyperparameters")]
    pub hyperparameters: GatewayInferenceFineTuningJobHyperparameters,
    #[serde(rename = "model")]
    pub model: String,
    #[serde(rename = "object")]
    pub object: GatewayInferenceFineTuningJobObject,
    #[serde(rename = "organization_id")]
    pub organization_id: String,
    #[serde(rename = "result_files")]
    pub result_files: Vec<String>,
    #[serde(rename = "status")]
    pub status: GatewayInferenceFineTuningJobStatus,
    #[serde(rename = "trained_tokens")]
    pub trained_tokens: Nullable<FiniteNumber>,
    #[serde(rename = "training_file")]
    pub training_file: String,
    #[serde(rename = "validation_file")]
    pub validation_file: Nullable<String>,
    #[serde(rename = "integrations", default)]
    pub integrations: Patch<Vec<GatewayInferenceFineTuningIntegration>>,
    #[serde(rename = "seed")]
    pub seed: FiniteNumber,
    #[serde(rename = "estimated_finish", default)]
    pub estimated_finish: Patch<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceFineTuningJob {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "created_at",
            "error",
            "fine_tuned_model",
            "finished_at",
            "hyperparameters",
            "model",
            "object",
            "organization_id",
            "result_files",
            "status",
            "trained_tokens",
            "training_file",
            "validation_file",
            "integrations",
            "seed",
            "estimated_finish",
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
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("error", &self.error)?;
        map.serialize_entry("fine_tuned_model", &self.fine_tuned_model)?;
        map.serialize_entry("finished_at", &self.finished_at)?;
        map.serialize_entry("hyperparameters", &self.hyperparameters)?;
        map.serialize_entry("model", &self.model)?;
        map.serialize_entry("object", &self.object)?;
        map.serialize_entry("organization_id", &self.organization_id)?;
        map.serialize_entry("result_files", &self.result_files)?;
        map.serialize_entry("status", &self.status)?;
        map.serialize_entry("trained_tokens", &self.trained_tokens)?;
        map.serialize_entry("training_file", &self.training_file)?;
        map.serialize_entry("validation_file", &self.validation_file)?;
        if !self.integrations.is_unset() {
            map.serialize_entry("integrations", &self.integrations)?;
        }
        map.serialize_entry("seed", &self.seed)?;
        if !self.estimated_finish.is_unset() {
            map.serialize_entry("estimated_finish", &self.estimated_finish)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceFineTuningJob {
    pub fn builder() -> GatewayInferenceFineTuningJobBuilder {
        GatewayInferenceFineTuningJobBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005028";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceFineTuningJobBuilder {
    id: Option<String>,
    created_at: Option<FiniteNumber>,
    error: Option<Nullable<GatewayInferenceFineTuningJobError>>,
    fine_tuned_model: Option<Nullable<String>>,
    finished_at: Option<Nullable<FiniteNumber>>,
    hyperparameters: Option<GatewayInferenceFineTuningJobHyperparameters>,
    model: Option<String>,
    object: Option<GatewayInferenceFineTuningJobObject>,
    organization_id: Option<String>,
    result_files: Option<Vec<String>>,
    status: Option<GatewayInferenceFineTuningJobStatus>,
    trained_tokens: Option<Nullable<FiniteNumber>>,
    training_file: Option<String>,
    validation_file: Option<Nullable<String>>,
    integrations: Patch<Vec<GatewayInferenceFineTuningIntegration>>,
    seed: Option<FiniteNumber>,
    estimated_finish: Patch<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceFineTuningJobBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn created_at(mut self, value: FiniteNumber) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn error(mut self, value: Nullable<GatewayInferenceFineTuningJobError>) -> Self {
        self.error = Some(value);
        self
    }
    pub fn fine_tuned_model(mut self, value: Nullable<String>) -> Self {
        self.fine_tuned_model = Some(value);
        self
    }
    pub fn finished_at(mut self, value: Nullable<FiniteNumber>) -> Self {
        self.finished_at = Some(value);
        self
    }
    pub fn hyperparameters(mut self, value: GatewayInferenceFineTuningJobHyperparameters) -> Self {
        self.hyperparameters = Some(value);
        self
    }
    pub fn model(mut self, value: String) -> Self {
        self.model = Some(value);
        self
    }
    pub fn object(mut self, value: GatewayInferenceFineTuningJobObject) -> Self {
        self.object = Some(value);
        self
    }
    pub fn organization_id(mut self, value: String) -> Self {
        self.organization_id = Some(value);
        self
    }
    pub fn result_files(mut self, value: Vec<String>) -> Self {
        self.result_files = Some(value);
        self
    }
    pub fn status(mut self, value: GatewayInferenceFineTuningJobStatus) -> Self {
        self.status = Some(value);
        self
    }
    pub fn trained_tokens(mut self, value: Nullable<FiniteNumber>) -> Self {
        self.trained_tokens = Some(value);
        self
    }
    pub fn training_file(mut self, value: String) -> Self {
        self.training_file = Some(value);
        self
    }
    pub fn validation_file(mut self, value: Nullable<String>) -> Self {
        self.validation_file = Some(value);
        self
    }
    pub fn integrations(
        mut self,
        value: Patch<Vec<GatewayInferenceFineTuningIntegration>>,
    ) -> Self {
        self.integrations = value;
        self
    }
    pub fn seed(mut self, value: FiniteNumber) -> Self {
        self.seed = Some(value);
        self
    }
    pub fn estimated_finish(mut self, value: Patch<FiniteNumber>) -> Self {
        self.estimated_finish = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceFineTuningJob> {
        Ok(GatewayInferenceFineTuningJob {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            error: self
                .error
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            fine_tuned_model: self
                .fine_tuned_model
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            finished_at: self
                .finished_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            hyperparameters: self
                .hyperparameters
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            model: self
                .model
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            organization_id: self
                .organization_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            result_files: self
                .result_files
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            trained_tokens: self
                .trained_tokens
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            training_file: self
                .training_file
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            validation_file: self
                .validation_file
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            integrations: self.integrations,
            seed: self
                .seed
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            estimated_finish: self.estimated_finish,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceFineTuningJob> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceFineTuningJob::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceFineTuningJobBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFineTuningJobBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceFineTuningJob {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFineTuningJob([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005136`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceFineTuningJobCheckpoint {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "created_at")]
    pub created_at: FiniteNumber,
    #[serde(rename = "fine_tuned_model_checkpoint")]
    pub fine_tuned_model_checkpoint: String,
    #[serde(rename = "step_number")]
    pub step_number: FiniteNumber,
    #[serde(rename = "metrics")]
    pub metrics: GatewayInferenceFineTuningJobCheckpointMetrics,
    #[serde(rename = "fine_tuning_job_id")]
    pub fine_tuning_job_id: String,
    #[serde(rename = "object")]
    pub object: GatewayInferenceFineTuningJobCheckpointObject,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceFineTuningJobCheckpoint {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "created_at",
            "fine_tuned_model_checkpoint",
            "step_number",
            "metrics",
            "fine_tuning_job_id",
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
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry(
            "fine_tuned_model_checkpoint",
            &self.fine_tuned_model_checkpoint,
        )?;
        map.serialize_entry("step_number", &self.step_number)?;
        map.serialize_entry("metrics", &self.metrics)?;
        map.serialize_entry("fine_tuning_job_id", &self.fine_tuning_job_id)?;
        map.serialize_entry("object", &self.object)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceFineTuningJobCheckpoint {
    pub fn builder() -> GatewayInferenceFineTuningJobCheckpointBuilder {
        GatewayInferenceFineTuningJobCheckpointBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005136";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceFineTuningJobCheckpointBuilder {
    id: Option<String>,
    created_at: Option<FiniteNumber>,
    fine_tuned_model_checkpoint: Option<String>,
    step_number: Option<FiniteNumber>,
    metrics: Option<GatewayInferenceFineTuningJobCheckpointMetrics>,
    fine_tuning_job_id: Option<String>,
    object: Option<GatewayInferenceFineTuningJobCheckpointObject>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceFineTuningJobCheckpointBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn created_at(mut self, value: FiniteNumber) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn fine_tuned_model_checkpoint(mut self, value: String) -> Self {
        self.fine_tuned_model_checkpoint = Some(value);
        self
    }
    pub fn step_number(mut self, value: FiniteNumber) -> Self {
        self.step_number = Some(value);
        self
    }
    pub fn metrics(mut self, value: GatewayInferenceFineTuningJobCheckpointMetrics) -> Self {
        self.metrics = Some(value);
        self
    }
    pub fn fine_tuning_job_id(mut self, value: String) -> Self {
        self.fine_tuning_job_id = Some(value);
        self
    }
    pub fn object(mut self, value: GatewayInferenceFineTuningJobCheckpointObject) -> Self {
        self.object = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceFineTuningJobCheckpoint> {
        Ok(GatewayInferenceFineTuningJobCheckpoint {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            fine_tuned_model_checkpoint: self
                .fine_tuned_model_checkpoint
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            step_number: self
                .step_number
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            metrics: self
                .metrics
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            fine_tuning_job_id: self
                .fine_tuning_job_id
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
    ) -> crate::Result<GatewayInferenceFineTuningJobCheckpoint> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceFineTuningJobCheckpoint::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceFineTuningJobCheckpointBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFineTuningJobCheckpointBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceFineTuningJobCheckpoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFineTuningJobCheckpoint([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005143`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceFineTuningJobCheckpointMetrics {
    #[serde(rename = "step", default)]
    pub step: Optional<FiniteNumber>,
    #[serde(rename = "train_loss", default)]
    pub train_loss: Optional<FiniteNumber>,
    #[serde(rename = "train_mean_token_accuracy", default)]
    pub train_mean_token_accuracy: Optional<FiniteNumber>,
    #[serde(rename = "valid_loss", default)]
    pub valid_loss: Optional<FiniteNumber>,
    #[serde(rename = "valid_mean_token_accuracy", default)]
    pub valid_mean_token_accuracy: Optional<FiniteNumber>,
    #[serde(rename = "full_valid_loss", default)]
    pub full_valid_loss: Optional<FiniteNumber>,
    #[serde(rename = "full_valid_mean_token_accuracy", default)]
    pub full_valid_mean_token_accuracy: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceFineTuningJobCheckpointMetrics {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "step",
            "train_loss",
            "train_mean_token_accuracy",
            "valid_loss",
            "valid_mean_token_accuracy",
            "full_valid_loss",
            "full_valid_mean_token_accuracy",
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
        if !self.step.is_unset() {
            map.serialize_entry("step", &self.step)?;
        }
        if !self.train_loss.is_unset() {
            map.serialize_entry("train_loss", &self.train_loss)?;
        }
        if !self.train_mean_token_accuracy.is_unset() {
            map.serialize_entry("train_mean_token_accuracy", &self.train_mean_token_accuracy)?;
        }
        if !self.valid_loss.is_unset() {
            map.serialize_entry("valid_loss", &self.valid_loss)?;
        }
        if !self.valid_mean_token_accuracy.is_unset() {
            map.serialize_entry("valid_mean_token_accuracy", &self.valid_mean_token_accuracy)?;
        }
        if !self.full_valid_loss.is_unset() {
            map.serialize_entry("full_valid_loss", &self.full_valid_loss)?;
        }
        if !self.full_valid_mean_token_accuracy.is_unset() {
            map.serialize_entry(
                "full_valid_mean_token_accuracy",
                &self.full_valid_mean_token_accuracy,
            )?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceFineTuningJobCheckpointMetrics {
    pub fn builder() -> GatewayInferenceFineTuningJobCheckpointMetricsBuilder {
        GatewayInferenceFineTuningJobCheckpointMetricsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005143";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceFineTuningJobCheckpointMetricsBuilder {
    step: Optional<FiniteNumber>,
    train_loss: Optional<FiniteNumber>,
    train_mean_token_accuracy: Optional<FiniteNumber>,
    valid_loss: Optional<FiniteNumber>,
    valid_mean_token_accuracy: Optional<FiniteNumber>,
    full_valid_loss: Optional<FiniteNumber>,
    full_valid_mean_token_accuracy: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceFineTuningJobCheckpointMetricsBuilder {
    pub fn step(mut self, value: Optional<FiniteNumber>) -> Self {
        self.step = value;
        self
    }
    pub fn train_loss(mut self, value: Optional<FiniteNumber>) -> Self {
        self.train_loss = value;
        self
    }
    pub fn train_mean_token_accuracy(mut self, value: Optional<FiniteNumber>) -> Self {
        self.train_mean_token_accuracy = value;
        self
    }
    pub fn valid_loss(mut self, value: Optional<FiniteNumber>) -> Self {
        self.valid_loss = value;
        self
    }
    pub fn valid_mean_token_accuracy(mut self, value: Optional<FiniteNumber>) -> Self {
        self.valid_mean_token_accuracy = value;
        self
    }
    pub fn full_valid_loss(mut self, value: Optional<FiniteNumber>) -> Self {
        self.full_valid_loss = value;
        self
    }
    pub fn full_valid_mean_token_accuracy(mut self, value: Optional<FiniteNumber>) -> Self {
        self.full_valid_mean_token_accuracy = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceFineTuningJobCheckpointMetrics> {
        Ok(GatewayInferenceFineTuningJobCheckpointMetrics {
            step: self.step,
            train_loss: self.train_loss,
            train_mean_token_accuracy: self.train_mean_token_accuracy,
            valid_loss: self.valid_loss,
            valid_mean_token_accuracy: self.valid_mean_token_accuracy,
            full_valid_loss: self.full_valid_loss,
            full_valid_mean_token_accuracy: self.full_valid_mean_token_accuracy,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceFineTuningJobCheckpointMetrics> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceFineTuningJobCheckpointMetrics::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceFineTuningJobCheckpointMetricsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFineTuningJobCheckpointMetricsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceFineTuningJobCheckpointMetrics {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFineTuningJobCheckpointMetrics([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005160`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceFineTuningJobCheckpointObject {
    FineTuningJobCheckpoint,
}
impl GatewayInferenceFineTuningJobCheckpointObject {
    pub fn as_str(&self) -> &str {
        match self {
            Self::FineTuningJobCheckpoint => "fine_tuning.job.checkpoint",
        }
    }
}
impl Serialize for GatewayInferenceFineTuningJobCheckpointObject {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceFineTuningJobCheckpointObject {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "fine_tuning.job.checkpoint" => Ok(Self::FineTuningJobCheckpoint),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceFineTuningJobCheckpointObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFineTuningJobCheckpointObject([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005034`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceFineTuningJobError {
    #[serde(rename = "code")]
    pub code: String,
    #[serde(rename = "message")]
    pub message: String,
    #[serde(rename = "param")]
    pub param: Nullable<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceFineTuningJobError {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["code", "message", "param"];
        if self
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
        map.serialize_entry("message", &self.message)?;
        map.serialize_entry("param", &self.param)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceFineTuningJobError {
    pub fn builder() -> GatewayInferenceFineTuningJobErrorBuilder {
        GatewayInferenceFineTuningJobErrorBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005034";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceFineTuningJobErrorBuilder {
    code: Option<String>,
    message: Option<String>,
    param: Option<Nullable<String>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceFineTuningJobErrorBuilder {
    pub fn code(mut self, value: String) -> Self {
        self.code = Some(value);
        self
    }
    pub fn message(mut self, value: String) -> Self {
        self.message = Some(value);
        self
    }
    pub fn param(mut self, value: Nullable<String>) -> Self {
        self.param = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceFineTuningJobError> {
        Ok(GatewayInferenceFineTuningJobError {
            code: self
                .code
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            message: self
                .message
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            param: self
                .param
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceFineTuningJobError> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceFineTuningJobError::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceFineTuningJobErrorBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFineTuningJobErrorBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceFineTuningJobError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFineTuningJobError([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005113`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceFineTuningJobEvent {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "created_at")]
    pub created_at: FiniteNumber,
    #[serde(rename = "level")]
    pub level: GatewayInferenceFineTuningJobEventLevel,
    #[serde(rename = "message")]
    pub message: String,
    #[serde(rename = "object")]
    pub object: GatewayInferenceFineTuningJobEventObject,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceFineTuningJobEvent {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "created_at", "level", "message", "object"];
        if self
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
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("level", &self.level)?;
        map.serialize_entry("message", &self.message)?;
        map.serialize_entry("object", &self.object)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceFineTuningJobEvent {
    pub fn builder() -> GatewayInferenceFineTuningJobEventBuilder {
        GatewayInferenceFineTuningJobEventBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005113";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceFineTuningJobEventBuilder {
    id: Option<String>,
    created_at: Option<FiniteNumber>,
    level: Option<GatewayInferenceFineTuningJobEventLevel>,
    message: Option<String>,
    object: Option<GatewayInferenceFineTuningJobEventObject>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceFineTuningJobEventBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn created_at(mut self, value: FiniteNumber) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn level(mut self, value: GatewayInferenceFineTuningJobEventLevel) -> Self {
        self.level = Some(value);
        self
    }
    pub fn message(mut self, value: String) -> Self {
        self.message = Some(value);
        self
    }
    pub fn object(mut self, value: GatewayInferenceFineTuningJobEventObject) -> Self {
        self.object = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceFineTuningJobEvent> {
        Ok(GatewayInferenceFineTuningJobEvent {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            level: self
                .level
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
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
    ) -> crate::Result<GatewayInferenceFineTuningJobEvent> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceFineTuningJobEvent::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceFineTuningJobEventBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFineTuningJobEventBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceFineTuningJobEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFineTuningJobEvent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005118`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceFineTuningJobEventLevel {
    Info,
    Warn,
    Error,
    Unknown(String),
}
impl GatewayInferenceFineTuningJobEventLevel {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Info => "info",
            Self::Warn => "warn",
            Self::Error => "error",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceFineTuningJobEventLevel {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceFineTuningJobEventLevel {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "info" => Self::Info,
            "warn" => Self::Warn,
            "error" => Self::Error,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceFineTuningJobEventLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFineTuningJobEventLevel([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005123`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceFineTuningJobEventObject {
    FineTuningJobEvent,
}
impl GatewayInferenceFineTuningJobEventObject {
    pub fn as_str(&self) -> &str {
        match self {
            Self::FineTuningJobEvent => "fine_tuning.job.event",
        }
    }
}
impl Serialize for GatewayInferenceFineTuningJobEventObject {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceFineTuningJobEventObject {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "fine_tuning.job.event" => Ok(Self::FineTuningJobEvent),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceFineTuningJobEventObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFineTuningJobEventObject([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005044`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceFineTuningJobHyperparameters {
    #[serde(rename = "n_epochs")]
    pub n_epochs: GatewayInferenceFineTuningJobHyperparametersNEpochs,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceFineTuningJobHyperparameters {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["n_epochs"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("n_epochs", &self.n_epochs)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceFineTuningJobHyperparameters {
    pub fn builder() -> GatewayInferenceFineTuningJobHyperparametersBuilder {
        GatewayInferenceFineTuningJobHyperparametersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005044";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceFineTuningJobHyperparametersBuilder {
    n_epochs: Option<GatewayInferenceFineTuningJobHyperparametersNEpochs>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceFineTuningJobHyperparametersBuilder {
    pub fn n_epochs(mut self, value: GatewayInferenceFineTuningJobHyperparametersNEpochs) -> Self {
        self.n_epochs = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceFineTuningJobHyperparameters> {
        Ok(GatewayInferenceFineTuningJobHyperparameters {
            n_epochs: self
                .n_epochs
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceFineTuningJobHyperparameters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceFineTuningJobHyperparameters::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceFineTuningJobHyperparametersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFineTuningJobHyperparametersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceFineTuningJobHyperparameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFineTuningJobHyperparameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005046`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceFineTuningJobHyperparametersNEpochs {
    Variant1(GatewayInferenceFineTuningJobHyperparametersNEpochsVariant1),
    Variant2(GatewayInferenceFineTuningJobHyperparametersNEpochsVariant2),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceFineTuningJobHyperparametersNEpochs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFineTuningJobHyperparametersNEpochs([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005047`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceFineTuningJobHyperparametersNEpochsVariant1 {
    Auto,
}
impl GatewayInferenceFineTuningJobHyperparametersNEpochsVariant1 {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Auto => "auto",
        }
    }
}
impl Serialize for GatewayInferenceFineTuningJobHyperparametersNEpochsVariant1 {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceFineTuningJobHyperparametersNEpochsVariant1 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "auto" => Ok(Self::Auto),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceFineTuningJobHyperparametersNEpochsVariant1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFineTuningJobHyperparametersNEpochsVariant1([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005048`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize)]
#[serde(transparent)]
pub struct GatewayInferenceFineTuningJobHyperparametersNEpochsVariant2(FiniteNumber);
impl GatewayInferenceFineTuningJobHyperparametersNEpochsVariant2 {
    pub fn new(value: FiniteNumber) -> crate::Result<Self> {
        crate::validation::parse(
            "s005048",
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
impl<'de> Deserialize<'de> for GatewayInferenceFineTuningJobHyperparametersNEpochsVariant2 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = FiniteNumber::deserialize(d)?;
        Self::new(value).map_err(|_| serde::de::Error::custom("number contract mismatch"))
    }
}
impl fmt::Debug for GatewayInferenceFineTuningJobHyperparametersNEpochsVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFineTuningJobHyperparametersNEpochsVariant2([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005050`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceFineTuningJobObject {
    FineTuningJob,
}
impl GatewayInferenceFineTuningJobObject {
    pub fn as_str(&self) -> &str {
        match self {
            Self::FineTuningJob => "fine_tuning.job",
        }
    }
}
impl Serialize for GatewayInferenceFineTuningJobObject {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceFineTuningJobObject {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "fine_tuning.job" => Ok(Self::FineTuningJob),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceFineTuningJobObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFineTuningJobObject([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005054`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceFineTuningJobStatus {
    ValidatingFiles,
    Queued,
    Running,
    Succeeded,
    Failed,
    Cancelled,
    Unknown(String),
}
impl GatewayInferenceFineTuningJobStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ValidatingFiles => "validating_files",
            Self::Queued => "queued",
            Self::Running => "running",
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceFineTuningJobStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceFineTuningJobStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "validating_files" => Self::ValidatingFiles,
            "queued" => Self::Queued,
            "running" => Self::Running,
            "succeeded" => Self::Succeeded,
            "failed" => Self::Failed,
            "cancelled" => Self::Cancelled,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceFineTuningJobStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFineTuningJobStatus([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003112`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceFunctionObject {
    #[serde(rename = "description", default)]
    pub description: Optional<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "parameters", default)]
    pub parameters: Optional<GatewayInferenceFunctionParameters>,
    #[serde(rename = "strict", default)]
    pub strict: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceFunctionObject {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["description", "name", "parameters", "strict"];
        if self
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
        if !self.parameters.is_unset() {
            map.serialize_entry("parameters", &self.parameters)?;
        }
        if !self.strict.is_unset() {
            map.serialize_entry("strict", &self.strict)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceFunctionObject {
    pub fn builder() -> GatewayInferenceFunctionObjectBuilder {
        GatewayInferenceFunctionObjectBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003112";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceFunctionObjectBuilder {
    description: Optional<String>,
    name: Option<String>,
    parameters: Optional<GatewayInferenceFunctionParameters>,
    strict: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceFunctionObjectBuilder {
    pub fn description(mut self, value: Optional<String>) -> Self {
        self.description = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn parameters(mut self, value: Optional<GatewayInferenceFunctionParameters>) -> Self {
        self.parameters = value;
        self
    }
    pub fn strict(mut self, value: Patch<bool>) -> Self {
        self.strict = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceFunctionObject> {
        Ok(GatewayInferenceFunctionObject {
            description: self.description,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            parameters: self.parameters,
            strict: self.strict,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceFunctionObject> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceFunctionObject::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceFunctionObjectBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFunctionObjectBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceFunctionObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFunctionObject([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003119`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceFunctionParameters {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceFunctionParameters {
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
impl GatewayInferenceFunctionParameters {
    pub fn builder() -> GatewayInferenceFunctionParametersBuilder {
        GatewayInferenceFunctionParametersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003119";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceFunctionParametersBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceFunctionParametersBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceFunctionParameters> {
        Ok(GatewayInferenceFunctionParameters {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceFunctionParameters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceFunctionParameters::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceFunctionParametersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFunctionParametersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceFunctionParameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFunctionParameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003992`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceFunctionTool {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceFunctionToolType,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "parameters")]
    pub parameters: GatewayInferenceFunctionToolParameters,
    #[serde(rename = "strict")]
    pub strict: bool,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceFunctionTool {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "name", "description", "parameters", "strict"];
        if self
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
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        map.serialize_entry("parameters", &self.parameters)?;
        map.serialize_entry("strict", &self.strict)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceFunctionTool {
    pub fn builder() -> GatewayInferenceFunctionToolBuilder {
        GatewayInferenceFunctionToolBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003992";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceFunctionToolBuilder {
    r#type: Option<GatewayInferenceFunctionToolType>,
    name: Option<String>,
    description: Patch<String>,
    parameters: Option<GatewayInferenceFunctionToolParameters>,
    strict: Option<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceFunctionToolBuilder {
    pub fn r#type(mut self, value: GatewayInferenceFunctionToolType) -> Self {
        self.r#type = Some(value);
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
    pub fn parameters(mut self, value: GatewayInferenceFunctionToolParameters) -> Self {
        self.parameters = Some(value);
        self
    }
    pub fn strict(mut self, value: bool) -> Self {
        self.strict = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceFunctionTool> {
        Ok(GatewayInferenceFunctionTool {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            parameters: self
                .parameters
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            strict: self
                .strict
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceFunctionTool> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceFunctionTool::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceFunctionToolBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFunctionToolBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceFunctionTool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFunctionTool([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004184`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceFunctionToolCall {
    #[serde(rename = "id", default)]
    pub id: Optional<String>,
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceFunctionToolCallType,
    #[serde(rename = "call_id")]
    pub call_id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "arguments")]
    pub arguments: String,
    #[serde(rename = "status", default)]
    pub status: Optional<GatewayInferenceFunctionToolCallStatus>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceFunctionToolCall {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "type", "call_id", "name", "arguments", "status"];
        if self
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
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("call_id", &self.call_id)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("arguments", &self.arguments)?;
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceFunctionToolCall {
    pub fn builder() -> GatewayInferenceFunctionToolCallBuilder {
        GatewayInferenceFunctionToolCallBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004184";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceFunctionToolCallBuilder {
    id: Optional<String>,
    r#type: Option<GatewayInferenceFunctionToolCallType>,
    call_id: Option<String>,
    name: Option<String>,
    arguments: Option<String>,
    status: Optional<GatewayInferenceFunctionToolCallStatus>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceFunctionToolCallBuilder {
    pub fn id(mut self, value: Optional<String>) -> Self {
        self.id = value;
        self
    }
    pub fn r#type(mut self, value: GatewayInferenceFunctionToolCallType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn call_id(mut self, value: String) -> Self {
        self.call_id = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn arguments(mut self, value: String) -> Self {
        self.arguments = Some(value);
        self
    }
    pub fn status(mut self, value: Optional<GatewayInferenceFunctionToolCallStatus>) -> Self {
        self.status = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceFunctionToolCall> {
        Ok(GatewayInferenceFunctionToolCall {
            id: self.id,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            call_id: self
                .call_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            arguments: self
                .arguments
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self.status,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceFunctionToolCall> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceFunctionToolCall::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceFunctionToolCallBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFunctionToolCallBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceFunctionToolCall {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFunctionToolCall([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005362`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceFunctionToolCallOutputResource {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceFunctionToolCallOutputResourceType,
    #[serde(rename = "call_id")]
    pub call_id: String,
    #[serde(rename = "output")]
    pub output: String,
    #[serde(rename = "status", default)]
    pub status: Optional<GatewayInferenceFunctionToolCallOutputResourceStatus>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceFunctionToolCallOutputResource {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "type", "call_id", "output", "status"];
        if self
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
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("call_id", &self.call_id)?;
        map.serialize_entry("output", &self.output)?;
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceFunctionToolCallOutputResource {
    pub fn builder() -> GatewayInferenceFunctionToolCallOutputResourceBuilder {
        GatewayInferenceFunctionToolCallOutputResourceBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005362";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceFunctionToolCallOutputResourceBuilder {
    id: Option<String>,
    r#type: Option<GatewayInferenceFunctionToolCallOutputResourceType>,
    call_id: Option<String>,
    output: Option<String>,
    status: Optional<GatewayInferenceFunctionToolCallOutputResourceStatus>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceFunctionToolCallOutputResourceBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn r#type(mut self, value: GatewayInferenceFunctionToolCallOutputResourceType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn call_id(mut self, value: String) -> Self {
        self.call_id = Some(value);
        self
    }
    pub fn output(mut self, value: String) -> Self {
        self.output = Some(value);
        self
    }
    pub fn status(
        mut self,
        value: Optional<GatewayInferenceFunctionToolCallOutputResourceStatus>,
    ) -> Self {
        self.status = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceFunctionToolCallOutputResource> {
        Ok(GatewayInferenceFunctionToolCallOutputResource {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            call_id: self
                .call_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            output: self
                .output
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self.status,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceFunctionToolCallOutputResource> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceFunctionToolCallOutputResource::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceFunctionToolCallOutputResourceBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFunctionToolCallOutputResourceBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceFunctionToolCallOutputResource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFunctionToolCallOutputResource([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005370`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceFunctionToolCallOutputResourceStatus {
    InProgress,
    Completed,
    Incomplete,
    Unknown(String),
}
impl GatewayInferenceFunctionToolCallOutputResourceStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::InProgress => "in_progress",
            Self::Completed => "completed",
            Self::Incomplete => "incomplete",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceFunctionToolCallOutputResourceStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceFunctionToolCallOutputResourceStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "in_progress" => Self::InProgress,
            "completed" => Self::Completed,
            "incomplete" => Self::Incomplete,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceFunctionToolCallOutputResourceStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFunctionToolCallOutputResourceStatus([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005366`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceFunctionToolCallOutputResourceType {
    FunctionCallOutput,
}
impl GatewayInferenceFunctionToolCallOutputResourceType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::FunctionCallOutput => "function_call_output",
        }
    }
}
impl Serialize for GatewayInferenceFunctionToolCallOutputResourceType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceFunctionToolCallOutputResourceType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "function_call_output" => Ok(Self::FunctionCallOutput),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceFunctionToolCallOutputResourceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFunctionToolCallOutputResourceType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005349`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceFunctionToolCallResource {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceFunctionToolCallResourceType,
    #[serde(rename = "call_id")]
    pub call_id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "arguments")]
    pub arguments: String,
    #[serde(rename = "status", default)]
    pub status: Optional<GatewayInferenceFunctionToolCallResourceStatus>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceFunctionToolCallResource {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "type", "call_id", "name", "arguments", "status"];
        if self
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
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("call_id", &self.call_id)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("arguments", &self.arguments)?;
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceFunctionToolCallResource {
    pub fn builder() -> GatewayInferenceFunctionToolCallResourceBuilder {
        GatewayInferenceFunctionToolCallResourceBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005349";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceFunctionToolCallResourceBuilder {
    id: Option<String>,
    r#type: Option<GatewayInferenceFunctionToolCallResourceType>,
    call_id: Option<String>,
    name: Option<String>,
    arguments: Option<String>,
    status: Optional<GatewayInferenceFunctionToolCallResourceStatus>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceFunctionToolCallResourceBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn r#type(mut self, value: GatewayInferenceFunctionToolCallResourceType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn call_id(mut self, value: String) -> Self {
        self.call_id = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn arguments(mut self, value: String) -> Self {
        self.arguments = Some(value);
        self
    }
    pub fn status(
        mut self,
        value: Optional<GatewayInferenceFunctionToolCallResourceStatus>,
    ) -> Self {
        self.status = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceFunctionToolCallResource> {
        Ok(GatewayInferenceFunctionToolCallResource {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            call_id: self
                .call_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            arguments: self
                .arguments
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self.status,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceFunctionToolCallResource> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceFunctionToolCallResource::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceFunctionToolCallResourceBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFunctionToolCallResourceBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceFunctionToolCallResource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFunctionToolCallResource([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005358`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceFunctionToolCallResourceStatus {
    InProgress,
    Completed,
    Incomplete,
    Unknown(String),
}
impl GatewayInferenceFunctionToolCallResourceStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::InProgress => "in_progress",
            Self::Completed => "completed",
            Self::Incomplete => "incomplete",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceFunctionToolCallResourceStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceFunctionToolCallResourceStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "in_progress" => Self::InProgress,
            "completed" => Self::Completed,
            "incomplete" => Self::Incomplete,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceFunctionToolCallResourceStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFunctionToolCallResourceStatus([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005353`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceFunctionToolCallResourceType {
    FunctionCall,
}
impl GatewayInferenceFunctionToolCallResourceType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::FunctionCall => "function_call",
        }
    }
}
impl Serialize for GatewayInferenceFunctionToolCallResourceType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceFunctionToolCallResourceType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "function_call" => Ok(Self::FunctionCall),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceFunctionToolCallResourceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFunctionToolCallResourceType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004194`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceFunctionToolCallStatus {
    InProgress,
    Completed,
    Incomplete,
    Unknown(String),
}
impl GatewayInferenceFunctionToolCallStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::InProgress => "in_progress",
            Self::Completed => "completed",
            Self::Incomplete => "incomplete",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceFunctionToolCallStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceFunctionToolCallStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "in_progress" => Self::InProgress,
            "completed" => Self::Completed,
            "incomplete" => Self::Incomplete,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceFunctionToolCallStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFunctionToolCallStatus([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004189`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceFunctionToolCallType {
    FunctionCall,
}
impl GatewayInferenceFunctionToolCallType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::FunctionCall => "function_call",
        }
    }
}
impl Serialize for GatewayInferenceFunctionToolCallType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceFunctionToolCallType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "function_call" => Ok(Self::FunctionCall),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceFunctionToolCallType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFunctionToolCallType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004000`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceFunctionToolParameters {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceFunctionToolParameters {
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
impl GatewayInferenceFunctionToolParameters {
    pub fn builder() -> GatewayInferenceFunctionToolParametersBuilder {
        GatewayInferenceFunctionToolParametersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004000";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceFunctionToolParametersBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceFunctionToolParametersBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceFunctionToolParameters> {
        Ok(GatewayInferenceFunctionToolParameters {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceFunctionToolParameters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceFunctionToolParameters::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceFunctionToolParametersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFunctionToolParametersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceFunctionToolParameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFunctionToolParameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003995`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceFunctionToolType {
    Function,
}
impl GatewayInferenceFunctionToolType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Function => "function",
        }
    }
}
impl Serialize for GatewayInferenceFunctionToolType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceFunctionToolType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "function" => Ok(Self::Function),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceFunctionToolType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFunctionToolType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004581`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceImage {
    #[serde(rename = "b64_json", default)]
    pub b64_json: Optional<String>,
    #[serde(rename = "url", default)]
    pub url: Optional<String>,
    #[serde(rename = "revised_prompt", default)]
    pub revised_prompt: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceImage {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["b64_json", "url", "revised_prompt"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.b64_json.is_unset() {
            map.serialize_entry("b64_json", &self.b64_json)?;
        }
        if !self.url.is_unset() {
            map.serialize_entry("url", &self.url)?;
        }
        if !self.revised_prompt.is_unset() {
            map.serialize_entry("revised_prompt", &self.revised_prompt)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceImage {
    pub fn builder() -> GatewayInferenceImageBuilder {
        GatewayInferenceImageBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004581";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceImageBuilder {
    b64_json: Optional<String>,
    url: Optional<String>,
    revised_prompt: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceImageBuilder {
    pub fn b64_json(mut self, value: Optional<String>) -> Self {
        self.b64_json = value;
        self
    }
    pub fn url(mut self, value: Optional<String>) -> Self {
        self.url = value;
        self
    }
    pub fn revised_prompt(mut self, value: Optional<String>) -> Self {
        self.revised_prompt = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceImage> {
        Ok(GatewayInferenceImage {
            b64_json: self.b64_json,
            url: self.url,
            revised_prompt: self.revised_prompt,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceImage> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceImage::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceImageBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceImageBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceImage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceImage([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004576`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceImagesResponse {
    #[serde(rename = "created")]
    pub created: FiniteNumber,
    #[serde(rename = "data")]
    pub data: Vec<GatewayInferenceImage>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceImagesResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["created", "data"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("created", &self.created)?;
        map.serialize_entry("data", &self.data)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceImagesResponse {
    pub fn builder() -> GatewayInferenceImagesResponseBuilder {
        GatewayInferenceImagesResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004576";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceImagesResponseBuilder {
    created: Option<FiniteNumber>,
    data: Option<Vec<GatewayInferenceImage>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceImagesResponseBuilder {
    pub fn created(mut self, value: FiniteNumber) -> Self {
        self.created = Some(value);
        self
    }
    pub fn data(mut self, value: Vec<GatewayInferenceImage>) -> Self {
        self.data = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceImagesResponse> {
        Ok(GatewayInferenceImagesResponse {
            created: self
                .created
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
    ) -> crate::Result<GatewayInferenceImagesResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceImagesResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceImagesResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceImagesResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceImagesResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceImagesResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003645`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputAnnotation {
    Variant1(GatewayInferenceInputFileCitation),
    Variant2(GatewayInferenceInputUrlCitation),
    Variant3(GatewayInferenceInputFilePath),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputAnnotation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputAnnotation([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005449`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputAutoChunkingStrategyRequestParam {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputAutoChunkingStrategyRequestParamType,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputAutoChunkingStrategyRequestParam {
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
impl GatewayInferenceInputAutoChunkingStrategyRequestParam {
    pub fn builder() -> GatewayInferenceInputAutoChunkingStrategyRequestParamBuilder {
        GatewayInferenceInputAutoChunkingStrategyRequestParamBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005449";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputAutoChunkingStrategyRequestParamBuilder {
    r#type: Option<GatewayInferenceInputAutoChunkingStrategyRequestParamType>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputAutoChunkingStrategyRequestParamBuilder {
    pub fn r#type(
        mut self,
        value: GatewayInferenceInputAutoChunkingStrategyRequestParamType,
    ) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputAutoChunkingStrategyRequestParam> {
        Ok(GatewayInferenceInputAutoChunkingStrategyRequestParam {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputAutoChunkingStrategyRequestParam> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputAutoChunkingStrategyRequestParam::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputAutoChunkingStrategyRequestParamBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputAutoChunkingStrategyRequestParamBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputAutoChunkingStrategyRequestParam {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputAutoChunkingStrategyRequestParam([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005452`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputAutoChunkingStrategyRequestParamType {
    Auto,
}
impl GatewayInferenceInputAutoChunkingStrategyRequestParamType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Auto => "auto",
        }
    }
}
impl Serialize for GatewayInferenceInputAutoChunkingStrategyRequestParamType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputAutoChunkingStrategyRequestParamType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "auto" => Ok(Self::Auto),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputAutoChunkingStrategyRequestParamType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputAutoChunkingStrategyRequestParamType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005628`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputBedrockBatchJob {
    #[serde(rename = "input_file_id")]
    pub input_file_id: String,
    #[serde(rename = "completion_window")]
    pub completion_window: GatewayInferenceInputBedrockBatchJobCompletionWindow,
    #[serde(rename = "endpoint")]
    pub endpoint: GatewayInferenceInputBedrockBatchJobEndpoint,
    #[serde(rename = "metadata", default)]
    pub metadata: Patch<GatewayInferenceInputBedrockBatchJobMetadata>,
    #[serde(rename = "job_name", default)]
    pub job_name: Optional<String>,
    #[serde(rename = "output_data_config", default)]
    pub output_data_config: Optional<String>,
    #[serde(rename = "model")]
    pub model: String,
    #[serde(rename = "role_arn")]
    pub role_arn: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputBedrockBatchJob {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "input_file_id",
            "completion_window",
            "endpoint",
            "metadata",
            "job_name",
            "output_data_config",
            "model",
            "role_arn",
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
        map.serialize_entry("input_file_id", &self.input_file_id)?;
        map.serialize_entry("completion_window", &self.completion_window)?;
        map.serialize_entry("endpoint", &self.endpoint)?;
        if !self.metadata.is_unset() {
            map.serialize_entry("metadata", &self.metadata)?;
        }
        if !self.job_name.is_unset() {
            map.serialize_entry("job_name", &self.job_name)?;
        }
        if !self.output_data_config.is_unset() {
            map.serialize_entry("output_data_config", &self.output_data_config)?;
        }
        map.serialize_entry("model", &self.model)?;
        map.serialize_entry("role_arn", &self.role_arn)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputBedrockBatchJob {
    pub fn builder() -> GatewayInferenceInputBedrockBatchJobBuilder {
        GatewayInferenceInputBedrockBatchJobBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005628";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputBedrockBatchJobBuilder {
    input_file_id: Option<String>,
    completion_window: Option<GatewayInferenceInputBedrockBatchJobCompletionWindow>,
    endpoint: Option<GatewayInferenceInputBedrockBatchJobEndpoint>,
    metadata: Patch<GatewayInferenceInputBedrockBatchJobMetadata>,
    job_name: Optional<String>,
    output_data_config: Optional<String>,
    model: Option<String>,
    role_arn: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputBedrockBatchJobBuilder {
    pub fn input_file_id(mut self, value: String) -> Self {
        self.input_file_id = Some(value);
        self
    }
    pub fn completion_window(
        mut self,
        value: GatewayInferenceInputBedrockBatchJobCompletionWindow,
    ) -> Self {
        self.completion_window = Some(value);
        self
    }
    pub fn endpoint(mut self, value: GatewayInferenceInputBedrockBatchJobEndpoint) -> Self {
        self.endpoint = Some(value);
        self
    }
    pub fn metadata(mut self, value: Patch<GatewayInferenceInputBedrockBatchJobMetadata>) -> Self {
        self.metadata = value;
        self
    }
    pub fn job_name(mut self, value: Optional<String>) -> Self {
        self.job_name = value;
        self
    }
    pub fn output_data_config(mut self, value: Optional<String>) -> Self {
        self.output_data_config = value;
        self
    }
    pub fn model(mut self, value: String) -> Self {
        self.model = Some(value);
        self
    }
    pub fn role_arn(mut self, value: String) -> Self {
        self.role_arn = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputBedrockBatchJob> {
        Ok(GatewayInferenceInputBedrockBatchJob {
            input_file_id: self
                .input_file_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            completion_window: self
                .completion_window
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            endpoint: self
                .endpoint
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            metadata: self.metadata,
            job_name: self.job_name,
            output_data_config: self.output_data_config,
            model: self
                .model
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            role_arn: self
                .role_arn
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputBedrockBatchJob> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputBedrockBatchJob::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputBedrockBatchJobBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputBedrockBatchJobBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputBedrockBatchJob {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputBedrockBatchJob([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005632`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputBedrockBatchJobCompletionWindow {
    Immediate,
    Model24h,
    Unknown(String),
}
impl GatewayInferenceInputBedrockBatchJobCompletionWindow {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Immediate => "immediate",
            Self::Model24h => "24h",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputBedrockBatchJobCompletionWindow {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputBedrockBatchJobCompletionWindow {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "immediate" => Self::Immediate,
            "24h" => Self::Model24h,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputBedrockBatchJobCompletionWindow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputBedrockBatchJobCompletionWindow([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005635`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputBedrockBatchJobEndpoint {
    V1ChatCompletions,
    V1Completions,
    V1Embeddings,
    Unknown(String),
}
impl GatewayInferenceInputBedrockBatchJobEndpoint {
    pub fn as_str(&self) -> &str {
        match self {
            Self::V1ChatCompletions => "/v1/chat/completions",
            Self::V1Completions => "/v1/completions",
            Self::V1Embeddings => "/v1/embeddings",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputBedrockBatchJobEndpoint {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputBedrockBatchJobEndpoint {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "/v1/chat/completions" => Self::V1ChatCompletions,
            "/v1/completions" => Self::V1Completions,
            "/v1/embeddings" => Self::V1Embeddings,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputBedrockBatchJobEndpoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputBedrockBatchJobEndpoint([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005641`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceInputBedrockBatchJobMetadata(
    Intersection<GatewayInferenceInputBedrockBatchJobMetadataLeft, GatewayJsonObject>,
);
impl GatewayInferenceInputBedrockBatchJobMetadata {
    pub fn new(
        left: GatewayInferenceInputBedrockBatchJobMetadataLeft,
        right: GatewayJsonObject,
    ) -> crate::Result<Self> {
        Intersection::new(left, right).map(Self)
    }
    pub fn left(&self) -> &GatewayInferenceInputBedrockBatchJobMetadataLeft {
        self.0.left()
    }
    pub fn right(&self) -> &GatewayJsonObject {
        self.0.right()
    }
}
impl fmt::Debug for GatewayInferenceInputBedrockBatchJobMetadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputBedrockBatchJobMetadata([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005642`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputBedrockBatchJobMetadataLeft {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputBedrockBatchJobMetadataLeft {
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
impl GatewayInferenceInputBedrockBatchJobMetadataLeft {
    pub fn builder() -> GatewayInferenceInputBedrockBatchJobMetadataLeftBuilder {
        GatewayInferenceInputBedrockBatchJobMetadataLeftBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005642";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputBedrockBatchJobMetadataLeftBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputBedrockBatchJobMetadataLeftBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputBedrockBatchJobMetadataLeft> {
        Ok(GatewayInferenceInputBedrockBatchJobMetadataLeft {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputBedrockBatchJobMetadataLeft> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputBedrockBatchJobMetadataLeft::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputBedrockBatchJobMetadataLeftBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputBedrockBatchJobMetadataLeftBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputBedrockBatchJobMetadataLeft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputBedrockBatchJobMetadataLeft([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004941`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputBedrockFinetuneJob {
    #[serde(rename = "model")]
    pub model: String,
    #[serde(rename = "training_file")]
    pub training_file: String,
    #[serde(rename = "validation_file", default)]
    pub validation_file: Optional<String>,
    #[serde(rename = "suffix")]
    pub suffix: String,
    #[serde(rename = "method")]
    pub method: GatewayInferenceInputBedrockFinetuneJobMethod,
    #[serde(rename = "job_name", default)]
    pub job_name: Optional<String>,
    #[serde(rename = "role_arn", default)]
    pub role_arn: Optional<String>,
    #[serde(rename = "output_file", default)]
    pub output_file: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputBedrockFinetuneJob {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "model",
            "training_file",
            "validation_file",
            "suffix",
            "method",
            "job_name",
            "role_arn",
            "output_file",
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
        map.serialize_entry("model", &self.model)?;
        map.serialize_entry("training_file", &self.training_file)?;
        if !self.validation_file.is_unset() {
            map.serialize_entry("validation_file", &self.validation_file)?;
        }
        map.serialize_entry("suffix", &self.suffix)?;
        map.serialize_entry("method", &self.method)?;
        if !self.job_name.is_unset() {
            map.serialize_entry("job_name", &self.job_name)?;
        }
        if !self.role_arn.is_unset() {
            map.serialize_entry("role_arn", &self.role_arn)?;
        }
        if !self.output_file.is_unset() {
            map.serialize_entry("output_file", &self.output_file)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputBedrockFinetuneJob {
    pub fn builder() -> GatewayInferenceInputBedrockFinetuneJobBuilder {
        GatewayInferenceInputBedrockFinetuneJobBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004941";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputBedrockFinetuneJobBuilder {
    model: Option<String>,
    training_file: Option<String>,
    validation_file: Optional<String>,
    suffix: Option<String>,
    method: Option<GatewayInferenceInputBedrockFinetuneJobMethod>,
    job_name: Optional<String>,
    role_arn: Optional<String>,
    output_file: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputBedrockFinetuneJobBuilder {
    pub fn model(mut self, value: String) -> Self {
        self.model = Some(value);
        self
    }
    pub fn training_file(mut self, value: String) -> Self {
        self.training_file = Some(value);
        self
    }
    pub fn validation_file(mut self, value: Optional<String>) -> Self {
        self.validation_file = value;
        self
    }
    pub fn suffix(mut self, value: String) -> Self {
        self.suffix = Some(value);
        self
    }
    pub fn method(mut self, value: GatewayInferenceInputBedrockFinetuneJobMethod) -> Self {
        self.method = Some(value);
        self
    }
    pub fn job_name(mut self, value: Optional<String>) -> Self {
        self.job_name = value;
        self
    }
    pub fn role_arn(mut self, value: Optional<String>) -> Self {
        self.role_arn = value;
        self
    }
    pub fn output_file(mut self, value: Optional<String>) -> Self {
        self.output_file = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputBedrockFinetuneJob> {
        Ok(GatewayInferenceInputBedrockFinetuneJob {
            model: self
                .model
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            training_file: self
                .training_file
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            validation_file: self.validation_file,
            suffix: self
                .suffix
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            method: self
                .method
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            job_name: self.job_name,
            role_arn: self.role_arn,
            output_file: self.output_file,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputBedrockFinetuneJob> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputBedrockFinetuneJob::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputBedrockFinetuneJobBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputBedrockFinetuneJobBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputBedrockFinetuneJob {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputBedrockFinetuneJob([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004949`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputBedrockFinetuneJobMethod {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputBedrockFinetuneJobMethodType,
    #[serde(rename = "supervised", default)]
    pub supervised: Optional<GatewayInferenceInputBedrockFinetuneJobMethodSupervised>,
    #[serde(rename = "dpo", default)]
    pub dpo: Optional<GatewayInferenceInputBedrockFinetuneJobMethodDpo>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputBedrockFinetuneJobMethod {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "supervised", "dpo"];
        if self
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
        if !self.supervised.is_unset() {
            map.serialize_entry("supervised", &self.supervised)?;
        }
        if !self.dpo.is_unset() {
            map.serialize_entry("dpo", &self.dpo)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputBedrockFinetuneJobMethod {
    pub fn builder() -> GatewayInferenceInputBedrockFinetuneJobMethodBuilder {
        GatewayInferenceInputBedrockFinetuneJobMethodBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004949";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputBedrockFinetuneJobMethodBuilder {
    r#type: Option<GatewayInferenceInputBedrockFinetuneJobMethodType>,
    supervised: Optional<GatewayInferenceInputBedrockFinetuneJobMethodSupervised>,
    dpo: Optional<GatewayInferenceInputBedrockFinetuneJobMethodDpo>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputBedrockFinetuneJobMethodBuilder {
    pub fn r#type(mut self, value: GatewayInferenceInputBedrockFinetuneJobMethodType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn supervised(
        mut self,
        value: Optional<GatewayInferenceInputBedrockFinetuneJobMethodSupervised>,
    ) -> Self {
        self.supervised = value;
        self
    }
    pub fn dpo(
        mut self,
        value: Optional<GatewayInferenceInputBedrockFinetuneJobMethodDpo>,
    ) -> Self {
        self.dpo = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputBedrockFinetuneJobMethod> {
        Ok(GatewayInferenceInputBedrockFinetuneJobMethod {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            supervised: self.supervised,
            dpo: self.dpo,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputBedrockFinetuneJobMethod> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputBedrockFinetuneJobMethod::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputBedrockFinetuneJobMethodBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputBedrockFinetuneJobMethodBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputBedrockFinetuneJobMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputBedrockFinetuneJobMethod([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004963`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputBedrockFinetuneJobMethodDpo {
    #[serde(rename = "hyperparameters")]
    pub hyperparameters: GatewayInferenceInputBedrockFinetuneJobMethodDpoHyperparameters,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputBedrockFinetuneJobMethodDpo {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["hyperparameters"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("hyperparameters", &self.hyperparameters)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputBedrockFinetuneJobMethodDpo {
    pub fn builder() -> GatewayInferenceInputBedrockFinetuneJobMethodDpoBuilder {
        GatewayInferenceInputBedrockFinetuneJobMethodDpoBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004963";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputBedrockFinetuneJobMethodDpoBuilder {
    hyperparameters: Option<GatewayInferenceInputBedrockFinetuneJobMethodDpoHyperparameters>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputBedrockFinetuneJobMethodDpoBuilder {
    pub fn hyperparameters(
        mut self,
        value: GatewayInferenceInputBedrockFinetuneJobMethodDpoHyperparameters,
    ) -> Self {
        self.hyperparameters = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputBedrockFinetuneJobMethodDpo> {
        Ok(GatewayInferenceInputBedrockFinetuneJobMethodDpo {
            hyperparameters: self
                .hyperparameters
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputBedrockFinetuneJobMethodDpo> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputBedrockFinetuneJobMethodDpo::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputBedrockFinetuneJobMethodDpoBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputBedrockFinetuneJobMethodDpoBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputBedrockFinetuneJobMethodDpo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputBedrockFinetuneJobMethodDpo([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004965`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputBedrockFinetuneJobMethodDpoHyperparameters {
    #[serde(rename = "n_epochs")]
    pub n_epochs: FiniteNumber,
    #[serde(rename = "learning_rate_multiplier")]
    pub learning_rate_multiplier: FiniteNumber,
    #[serde(rename = "batch_size")]
    pub batch_size: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputBedrockFinetuneJobMethodDpoHyperparameters {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["n_epochs", "learning_rate_multiplier", "batch_size"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("n_epochs", &self.n_epochs)?;
        map.serialize_entry("learning_rate_multiplier", &self.learning_rate_multiplier)?;
        map.serialize_entry("batch_size", &self.batch_size)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputBedrockFinetuneJobMethodDpoHyperparameters {
    pub fn builder() -> GatewayInferenceInputBedrockFinetuneJobMethodDpoHyperparametersBuilder {
        GatewayInferenceInputBedrockFinetuneJobMethodDpoHyperparametersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004965";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputBedrockFinetuneJobMethodDpoHyperparametersBuilder {
    n_epochs: Option<FiniteNumber>,
    learning_rate_multiplier: Option<FiniteNumber>,
    batch_size: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputBedrockFinetuneJobMethodDpoHyperparametersBuilder {
    pub fn n_epochs(mut self, value: FiniteNumber) -> Self {
        self.n_epochs = Some(value);
        self
    }
    pub fn learning_rate_multiplier(mut self, value: FiniteNumber) -> Self {
        self.learning_rate_multiplier = Some(value);
        self
    }
    pub fn batch_size(mut self, value: FiniteNumber) -> Self {
        self.batch_size = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceInputBedrockFinetuneJobMethodDpoHyperparameters> {
        Ok(
            GatewayInferenceInputBedrockFinetuneJobMethodDpoHyperparameters {
                n_epochs: self
                    .n_epochs
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                learning_rate_multiplier: self
                    .learning_rate_multiplier
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                batch_size: self
                    .batch_size
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputBedrockFinetuneJobMethodDpoHyperparameters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputBedrockFinetuneJobMethodDpoHyperparameters::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputBedrockFinetuneJobMethodDpoHyperparametersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceInputBedrockFinetuneJobMethodDpoHyperparametersBuilder([REDACTED])",
        )
    }
}
impl fmt::Debug for GatewayInferenceInputBedrockFinetuneJobMethodDpoHyperparameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputBedrockFinetuneJobMethodDpoHyperparameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004955`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputBedrockFinetuneJobMethodSupervised {
    #[serde(rename = "hyperparameters")]
    pub hyperparameters: GatewayInferenceInputBedrockFinetuneJobMethodSupervisedHyperparameters,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputBedrockFinetuneJobMethodSupervised {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["hyperparameters"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("hyperparameters", &self.hyperparameters)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputBedrockFinetuneJobMethodSupervised {
    pub fn builder() -> GatewayInferenceInputBedrockFinetuneJobMethodSupervisedBuilder {
        GatewayInferenceInputBedrockFinetuneJobMethodSupervisedBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004955";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputBedrockFinetuneJobMethodSupervisedBuilder {
    hyperparameters: Option<GatewayInferenceInputBedrockFinetuneJobMethodSupervisedHyperparameters>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputBedrockFinetuneJobMethodSupervisedBuilder {
    pub fn hyperparameters(
        mut self,
        value: GatewayInferenceInputBedrockFinetuneJobMethodSupervisedHyperparameters,
    ) -> Self {
        self.hyperparameters = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputBedrockFinetuneJobMethodSupervised> {
        Ok(GatewayInferenceInputBedrockFinetuneJobMethodSupervised {
            hyperparameters: self
                .hyperparameters
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputBedrockFinetuneJobMethodSupervised> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputBedrockFinetuneJobMethodSupervised::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputBedrockFinetuneJobMethodSupervisedBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputBedrockFinetuneJobMethodSupervisedBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputBedrockFinetuneJobMethodSupervised {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputBedrockFinetuneJobMethodSupervised([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004957`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputBedrockFinetuneJobMethodSupervisedHyperparameters {
    #[serde(rename = "n_epochs")]
    pub n_epochs: FiniteNumber,
    #[serde(rename = "learning_rate_multiplier")]
    pub learning_rate_multiplier: FiniteNumber,
    #[serde(rename = "batch_size")]
    pub batch_size: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputBedrockFinetuneJobMethodSupervisedHyperparameters {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["n_epochs", "learning_rate_multiplier", "batch_size"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("n_epochs", &self.n_epochs)?;
        map.serialize_entry("learning_rate_multiplier", &self.learning_rate_multiplier)?;
        map.serialize_entry("batch_size", &self.batch_size)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputBedrockFinetuneJobMethodSupervisedHyperparameters {
    pub fn builder() -> GatewayInferenceInputBedrockFinetuneJobMethodSupervisedHyperparametersBuilder
    {
        GatewayInferenceInputBedrockFinetuneJobMethodSupervisedHyperparametersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004957";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputBedrockFinetuneJobMethodSupervisedHyperparametersBuilder {
    n_epochs: Option<FiniteNumber>,
    learning_rate_multiplier: Option<FiniteNumber>,
    batch_size: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputBedrockFinetuneJobMethodSupervisedHyperparametersBuilder {
    pub fn n_epochs(mut self, value: FiniteNumber) -> Self {
        self.n_epochs = Some(value);
        self
    }
    pub fn learning_rate_multiplier(mut self, value: FiniteNumber) -> Self {
        self.learning_rate_multiplier = Some(value);
        self
    }
    pub fn batch_size(mut self, value: FiniteNumber) -> Self {
        self.batch_size = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceInputBedrockFinetuneJobMethodSupervisedHyperparameters> {
        Ok(
            GatewayInferenceInputBedrockFinetuneJobMethodSupervisedHyperparameters {
                n_epochs: self
                    .n_epochs
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                learning_rate_multiplier: self
                    .learning_rate_multiplier
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                batch_size: self
                    .batch_size
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputBedrockFinetuneJobMethodSupervisedHyperparameters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputBedrockFinetuneJobMethodSupervisedHyperparameters::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputBedrockFinetuneJobMethodSupervisedHyperparametersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputBedrockFinetuneJobMethodSupervisedHyperparametersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputBedrockFinetuneJobMethodSupervisedHyperparameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceInputBedrockFinetuneJobMethodSupervisedHyperparameters([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s004951`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputBedrockFinetuneJobMethodType {
    Supervised,
    Dpo,
    Unknown(String),
}
impl GatewayInferenceInputBedrockFinetuneJobMethodType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Supervised => "supervised",
            Self::Dpo => "dpo",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputBedrockFinetuneJobMethodType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputBedrockFinetuneJobMethodType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "supervised" => Self::Supervised,
            "dpo" => Self::Dpo,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputBedrockFinetuneJobMethodType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputBedrockFinetuneJobMethodType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002470`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputChatCompletionFunctionCallOption {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputChatCompletionFunctionCallOption {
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
impl GatewayInferenceInputChatCompletionFunctionCallOption {
    pub fn builder() -> GatewayInferenceInputChatCompletionFunctionCallOptionBuilder {
        GatewayInferenceInputChatCompletionFunctionCallOptionBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002470";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputChatCompletionFunctionCallOptionBuilder {
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputChatCompletionFunctionCallOptionBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputChatCompletionFunctionCallOption> {
        Ok(GatewayInferenceInputChatCompletionFunctionCallOption {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputChatCompletionFunctionCallOption> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputChatCompletionFunctionCallOption::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionFunctionCallOptionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionFunctionCallOptionBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionFunctionCallOption {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionFunctionCallOption([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002476`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputChatCompletionFunctions {
    #[serde(rename = "description", default)]
    pub description: Optional<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "parameters", default)]
    pub parameters: Optional<GatewayInferenceInputFunctionParameters>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputChatCompletionFunctions {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["description", "name", "parameters"];
        if self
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
        if !self.parameters.is_unset() {
            map.serialize_entry("parameters", &self.parameters)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputChatCompletionFunctions {
    pub fn builder() -> GatewayInferenceInputChatCompletionFunctionsBuilder {
        GatewayInferenceInputChatCompletionFunctionsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002476";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputChatCompletionFunctionsBuilder {
    description: Optional<String>,
    name: Option<String>,
    parameters: Optional<GatewayInferenceInputFunctionParameters>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputChatCompletionFunctionsBuilder {
    pub fn description(mut self, value: Optional<String>) -> Self {
        self.description = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn parameters(mut self, value: Optional<GatewayInferenceInputFunctionParameters>) -> Self {
        self.parameters = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputChatCompletionFunctions> {
        Ok(GatewayInferenceInputChatCompletionFunctions {
            description: self.description,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            parameters: self.parameters,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputChatCompletionFunctions> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputChatCompletionFunctions::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionFunctionsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionFunctionsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionFunctions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionFunctions([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002286`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputChatCompletionMessageToolCall {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputChatCompletionMessageToolCallType,
    #[serde(rename = "function")]
    pub function: GatewayInferenceInputChatCompletionMessageToolCallFunction,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputChatCompletionMessageToolCall {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "type", "function"];
        if self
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
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("function", &self.function)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputChatCompletionMessageToolCall {
    pub fn builder() -> GatewayInferenceInputChatCompletionMessageToolCallBuilder {
        GatewayInferenceInputChatCompletionMessageToolCallBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002286";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputChatCompletionMessageToolCallBuilder {
    id: Option<String>,
    r#type: Option<GatewayInferenceInputChatCompletionMessageToolCallType>,
    function: Option<GatewayInferenceInputChatCompletionMessageToolCallFunction>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputChatCompletionMessageToolCallBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn r#type(mut self, value: GatewayInferenceInputChatCompletionMessageToolCallType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn function(
        mut self,
        value: GatewayInferenceInputChatCompletionMessageToolCallFunction,
    ) -> Self {
        self.function = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputChatCompletionMessageToolCall> {
        Ok(GatewayInferenceInputChatCompletionMessageToolCall {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            function: self
                .function
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputChatCompletionMessageToolCall> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputChatCompletionMessageToolCall::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionMessageToolCallBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionMessageToolCallBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionMessageToolCall {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionMessageToolCall([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002291`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputChatCompletionMessageToolCallFunction {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "arguments")]
    pub arguments: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputChatCompletionMessageToolCallFunction {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "arguments"];
        if self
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
        map.serialize_entry("arguments", &self.arguments)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputChatCompletionMessageToolCallFunction {
    pub fn builder() -> GatewayInferenceInputChatCompletionMessageToolCallFunctionBuilder {
        GatewayInferenceInputChatCompletionMessageToolCallFunctionBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002291";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputChatCompletionMessageToolCallFunctionBuilder {
    name: Option<String>,
    arguments: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputChatCompletionMessageToolCallFunctionBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn arguments(mut self, value: String) -> Self {
        self.arguments = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceInputChatCompletionMessageToolCallFunction> {
        Ok(GatewayInferenceInputChatCompletionMessageToolCallFunction {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            arguments: self
                .arguments
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputChatCompletionMessageToolCallFunction> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputChatCompletionMessageToolCallFunction::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionMessageToolCallFunctionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionMessageToolCallFunctionBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionMessageToolCallFunction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionMessageToolCallFunction([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002290`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputChatCompletionMessageToolCallType {
    Function,
}
impl GatewayInferenceInputChatCompletionMessageToolCallType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Function => "function",
        }
    }
}
impl Serialize for GatewayInferenceInputChatCompletionMessageToolCallType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputChatCompletionMessageToolCallType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "function" => Ok(Self::Function),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionMessageToolCallType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionMessageToolCallType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002284`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceInputChatCompletionMessageToolCalls(
    Sequence<GatewayInferenceInputChatCompletionMessageToolCall>,
);
impl GatewayInferenceInputChatCompletionMessageToolCalls {
    pub fn new(value: Sequence<GatewayInferenceInputChatCompletionMessageToolCall>) -> Self {
        Self(value)
    }
    pub fn as_inner(&self) -> &Sequence<GatewayInferenceInputChatCompletionMessageToolCall> {
        &self.0
    }
    pub fn into_inner(self) -> Sequence<GatewayInferenceInputChatCompletionMessageToolCall> {
        self.0
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionMessageToolCalls {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionMessageToolCalls([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002453`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputChatCompletionNamedToolChoice {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputChatCompletionNamedToolChoiceType,
    #[serde(rename = "function")]
    pub function: GatewayInferenceInputChatCompletionNamedToolChoiceFunction,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputChatCompletionNamedToolChoice {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "function"];
        if self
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
        map.serialize_entry("function", &self.function)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputChatCompletionNamedToolChoice {
    pub fn builder() -> GatewayInferenceInputChatCompletionNamedToolChoiceBuilder {
        GatewayInferenceInputChatCompletionNamedToolChoiceBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002453";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputChatCompletionNamedToolChoiceBuilder {
    r#type: Option<GatewayInferenceInputChatCompletionNamedToolChoiceType>,
    function: Option<GatewayInferenceInputChatCompletionNamedToolChoiceFunction>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputChatCompletionNamedToolChoiceBuilder {
    pub fn r#type(mut self, value: GatewayInferenceInputChatCompletionNamedToolChoiceType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn function(
        mut self,
        value: GatewayInferenceInputChatCompletionNamedToolChoiceFunction,
    ) -> Self {
        self.function = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputChatCompletionNamedToolChoice> {
        Ok(GatewayInferenceInputChatCompletionNamedToolChoice {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            function: self
                .function
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputChatCompletionNamedToolChoice> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputChatCompletionNamedToolChoice::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionNamedToolChoiceBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionNamedToolChoiceBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionNamedToolChoice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionNamedToolChoice([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002457`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputChatCompletionNamedToolChoiceFunction {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputChatCompletionNamedToolChoiceFunction {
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
impl GatewayInferenceInputChatCompletionNamedToolChoiceFunction {
    pub fn builder() -> GatewayInferenceInputChatCompletionNamedToolChoiceFunctionBuilder {
        GatewayInferenceInputChatCompletionNamedToolChoiceFunctionBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002457";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputChatCompletionNamedToolChoiceFunctionBuilder {
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputChatCompletionNamedToolChoiceFunctionBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceInputChatCompletionNamedToolChoiceFunction> {
        Ok(GatewayInferenceInputChatCompletionNamedToolChoiceFunction {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputChatCompletionNamedToolChoiceFunction> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputChatCompletionNamedToolChoiceFunction::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionNamedToolChoiceFunctionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionNamedToolChoiceFunctionBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionNamedToolChoiceFunction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionNamedToolChoiceFunction([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002456`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputChatCompletionNamedToolChoiceType {
    Function,
}
impl GatewayInferenceInputChatCompletionNamedToolChoiceType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Function => "function",
        }
    }
}
impl Serialize for GatewayInferenceInputChatCompletionNamedToolChoiceType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputChatCompletionNamedToolChoiceType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "function" => Ok(Self::Function),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionNamedToolChoiceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionNamedToolChoiceType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002274`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputChatCompletionRequestAssistantMessage {
    #[serde(rename = "content", default)]
    pub content: Patch<String>,
    #[serde(rename = "role")]
    pub role: GatewayInferenceInputChatCompletionRequestAssistantMessageRole,
    #[serde(rename = "name", default)]
    pub name: Optional<String>,
    #[serde(rename = "tool_calls", default)]
    pub tool_calls: Optional<GatewayInferenceInputChatCompletionMessageToolCalls>,
    #[serde(rename = "function_call", default)]
    pub function_call:
        Patch<GatewayInferenceInputChatCompletionRequestAssistantMessageFunctionCall>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputChatCompletionRequestAssistantMessage {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["content", "role", "name", "tool_calls", "function_call"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.content.is_unset() {
            map.serialize_entry("content", &self.content)?;
        }
        map.serialize_entry("role", &self.role)?;
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.tool_calls.is_unset() {
            map.serialize_entry("tool_calls", &self.tool_calls)?;
        }
        if !self.function_call.is_unset() {
            map.serialize_entry("function_call", &self.function_call)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputChatCompletionRequestAssistantMessage {
    pub fn builder() -> GatewayInferenceInputChatCompletionRequestAssistantMessageBuilder {
        GatewayInferenceInputChatCompletionRequestAssistantMessageBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002274";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputChatCompletionRequestAssistantMessageBuilder {
    content: Patch<String>,
    role: Option<GatewayInferenceInputChatCompletionRequestAssistantMessageRole>,
    name: Optional<String>,
    tool_calls: Optional<GatewayInferenceInputChatCompletionMessageToolCalls>,
    function_call: Patch<GatewayInferenceInputChatCompletionRequestAssistantMessageFunctionCall>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputChatCompletionRequestAssistantMessageBuilder {
    pub fn content(mut self, value: Patch<String>) -> Self {
        self.content = value;
        self
    }
    pub fn role(
        mut self,
        value: GatewayInferenceInputChatCompletionRequestAssistantMessageRole,
    ) -> Self {
        self.role = Some(value);
        self
    }
    pub fn name(mut self, value: Optional<String>) -> Self {
        self.name = value;
        self
    }
    pub fn tool_calls(
        mut self,
        value: Optional<GatewayInferenceInputChatCompletionMessageToolCalls>,
    ) -> Self {
        self.tool_calls = value;
        self
    }
    pub fn function_call(
        mut self,
        value: Patch<GatewayInferenceInputChatCompletionRequestAssistantMessageFunctionCall>,
    ) -> Self {
        self.function_call = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceInputChatCompletionRequestAssistantMessage> {
        Ok(GatewayInferenceInputChatCompletionRequestAssistantMessage {
            content: self.content,
            role: self
                .role
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self.name,
            tool_calls: self.tool_calls,
            function_call: self.function_call,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputChatCompletionRequestAssistantMessage> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputChatCompletionRequestAssistantMessage::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionRequestAssistantMessageBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionRequestAssistantMessageBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionRequestAssistantMessage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionRequestAssistantMessage([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002297`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputChatCompletionRequestAssistantMessageFunctionCall {
    #[serde(rename = "arguments")]
    pub arguments: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputChatCompletionRequestAssistantMessageFunctionCall {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["arguments", "name"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("arguments", &self.arguments)?;
        map.serialize_entry("name", &self.name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputChatCompletionRequestAssistantMessageFunctionCall {
    pub fn builder() -> GatewayInferenceInputChatCompletionRequestAssistantMessageFunctionCallBuilder
    {
        GatewayInferenceInputChatCompletionRequestAssistantMessageFunctionCallBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002297";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputChatCompletionRequestAssistantMessageFunctionCallBuilder {
    arguments: Option<String>,
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputChatCompletionRequestAssistantMessageFunctionCallBuilder {
    pub fn arguments(mut self, value: String) -> Self {
        self.arguments = Some(value);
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
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceInputChatCompletionRequestAssistantMessageFunctionCall> {
        Ok(
            GatewayInferenceInputChatCompletionRequestAssistantMessageFunctionCall {
                arguments: self
                    .arguments
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                name: self
                    .name
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputChatCompletionRequestAssistantMessageFunctionCall> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputChatCompletionRequestAssistantMessageFunctionCall::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionRequestAssistantMessageFunctionCallBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionRequestAssistantMessageFunctionCallBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionRequestAssistantMessageFunctionCall {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceInputChatCompletionRequestAssistantMessageFunctionCall([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s002280`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputChatCompletionRequestAssistantMessageRole {
    Assistant,
}
impl GatewayInferenceInputChatCompletionRequestAssistantMessageRole {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Assistant => "assistant",
        }
    }
}
impl Serialize for GatewayInferenceInputChatCompletionRequestAssistantMessageRole {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputChatCompletionRequestAssistantMessageRole {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "assistant" => Ok(Self::Assistant),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionRequestAssistantMessageRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionRequestAssistantMessageRole([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002239`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputChatCompletionRequestDeveloperMessage {
    #[serde(rename = "content")]
    pub content: String,
    #[serde(rename = "role")]
    pub role: GatewayInferenceInputChatCompletionRequestDeveloperMessageRole,
    #[serde(rename = "name", default)]
    pub name: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputChatCompletionRequestDeveloperMessage {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["content", "role", "name"];
        if self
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
        map.serialize_entry("role", &self.role)?;
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputChatCompletionRequestDeveloperMessage {
    pub fn builder() -> GatewayInferenceInputChatCompletionRequestDeveloperMessageBuilder {
        GatewayInferenceInputChatCompletionRequestDeveloperMessageBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002239";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputChatCompletionRequestDeveloperMessageBuilder {
    content: Option<String>,
    role: Option<GatewayInferenceInputChatCompletionRequestDeveloperMessageRole>,
    name: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputChatCompletionRequestDeveloperMessageBuilder {
    pub fn content(mut self, value: String) -> Self {
        self.content = Some(value);
        self
    }
    pub fn role(
        mut self,
        value: GatewayInferenceInputChatCompletionRequestDeveloperMessageRole,
    ) -> Self {
        self.role = Some(value);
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
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceInputChatCompletionRequestDeveloperMessage> {
        Ok(GatewayInferenceInputChatCompletionRequestDeveloperMessage {
            content: self
                .content
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            role: self
                .role
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self.name,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputChatCompletionRequestDeveloperMessage> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputChatCompletionRequestDeveloperMessage::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionRequestDeveloperMessageBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionRequestDeveloperMessageBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionRequestDeveloperMessage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionRequestDeveloperMessage([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002243`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputChatCompletionRequestDeveloperMessageRole {
    Developer,
}
impl GatewayInferenceInputChatCompletionRequestDeveloperMessageRole {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Developer => "developer",
        }
    }
}
impl Serialize for GatewayInferenceInputChatCompletionRequestDeveloperMessageRole {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputChatCompletionRequestDeveloperMessageRole {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "developer" => Ok(Self::Developer),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionRequestDeveloperMessageRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionRequestDeveloperMessageRole([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002307`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputChatCompletionRequestFunctionMessage {
    #[serde(rename = "role")]
    pub role: GatewayInferenceInputChatCompletionRequestFunctionMessageRole,
    #[serde(rename = "content")]
    pub content: Nullable<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputChatCompletionRequestFunctionMessage {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["role", "content", "name"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("role", &self.role)?;
        map.serialize_entry("content", &self.content)?;
        map.serialize_entry("name", &self.name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputChatCompletionRequestFunctionMessage {
    pub fn builder() -> GatewayInferenceInputChatCompletionRequestFunctionMessageBuilder {
        GatewayInferenceInputChatCompletionRequestFunctionMessageBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002307";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputChatCompletionRequestFunctionMessageBuilder {
    role: Option<GatewayInferenceInputChatCompletionRequestFunctionMessageRole>,
    content: Option<Nullable<String>>,
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputChatCompletionRequestFunctionMessageBuilder {
    pub fn role(
        mut self,
        value: GatewayInferenceInputChatCompletionRequestFunctionMessageRole,
    ) -> Self {
        self.role = Some(value);
        self
    }
    pub fn content(mut self, value: Nullable<String>) -> Self {
        self.content = Some(value);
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
    pub fn build(self) -> crate::Result<GatewayInferenceInputChatCompletionRequestFunctionMessage> {
        Ok(GatewayInferenceInputChatCompletionRequestFunctionMessage {
            role: self
                .role
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            content: self
                .content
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
    ) -> crate::Result<GatewayInferenceInputChatCompletionRequestFunctionMessage> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputChatCompletionRequestFunctionMessage::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionRequestFunctionMessageBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionRequestFunctionMessageBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionRequestFunctionMessage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionRequestFunctionMessage([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002310`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputChatCompletionRequestFunctionMessageRole {
    Function,
}
impl GatewayInferenceInputChatCompletionRequestFunctionMessageRole {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Function => "function",
        }
    }
}
impl Serialize for GatewayInferenceInputChatCompletionRequestFunctionMessageRole {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputChatCompletionRequestFunctionMessageRole {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "function" => Ok(Self::Function),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionRequestFunctionMessageRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionRequestFunctionMessageRole([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002230`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputChatCompletionRequestMessage {
    Variant1(GatewayInferenceInputChatCompletionRequestSystemMessage),
    Variant2(GatewayInferenceInputChatCompletionRequestDeveloperMessage),
    Variant3(GatewayInferenceInputChatCompletionRequestUserMessage),
    Variant4(GatewayInferenceInputChatCompletionRequestAssistantMessage),
    Variant5(GatewayInferenceInputChatCompletionRequestToolMessage),
    Variant6(GatewayInferenceInputChatCompletionRequestFunctionMessage),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputChatCompletionRequestMessage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionRequestMessage([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002252`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputChatCompletionRequestMessageContentPart {
    Variant1(GatewayInferenceInputChatCompletionRequestMessageContentPartText),
    Variant2(GatewayInferenceInputChatCompletionRequestMessageContentPartImage),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputChatCompletionRequestMessageContentPart {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionRequestMessageContentPart([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002259`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputChatCompletionRequestMessageContentPartImage {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputChatCompletionRequestMessageContentPartImageType,
    #[serde(rename = "image_url")]
    pub image_url: GatewayInferenceInputChatCompletionRequestMessageContentPartImageImageUrl,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputChatCompletionRequestMessageContentPartImage {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "image_url"];
        if self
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
        map.serialize_entry("image_url", &self.image_url)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputChatCompletionRequestMessageContentPartImage {
    pub fn builder() -> GatewayInferenceInputChatCompletionRequestMessageContentPartImageBuilder {
        GatewayInferenceInputChatCompletionRequestMessageContentPartImageBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002259";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputChatCompletionRequestMessageContentPartImageBuilder {
    r#type: Option<GatewayInferenceInputChatCompletionRequestMessageContentPartImageType>,
    image_url: Option<GatewayInferenceInputChatCompletionRequestMessageContentPartImageImageUrl>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputChatCompletionRequestMessageContentPartImageBuilder {
    pub fn r#type(
        mut self,
        value: GatewayInferenceInputChatCompletionRequestMessageContentPartImageType,
    ) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn image_url(
        mut self,
        value: GatewayInferenceInputChatCompletionRequestMessageContentPartImageImageUrl,
    ) -> Self {
        self.image_url = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceInputChatCompletionRequestMessageContentPartImage> {
        Ok(
            GatewayInferenceInputChatCompletionRequestMessageContentPartImage {
                r#type: self
                    .r#type
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                image_url: self
                    .image_url
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputChatCompletionRequestMessageContentPartImage> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputChatCompletionRequestMessageContentPartImage::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionRequestMessageContentPartImageBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceInputChatCompletionRequestMessageContentPartImageBuilder([REDACTED])",
        )
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionRequestMessageContentPartImage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionRequestMessageContentPartImage([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002263`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputChatCompletionRequestMessageContentPartImageImageUrl {
    #[serde(rename = "url")]
    pub url: String,
    #[serde(rename = "detail", default)]
    pub detail:
        Optional<GatewayInferenceInputChatCompletionRequestMessageContentPartImageImageUrlDetail>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputChatCompletionRequestMessageContentPartImageImageUrl {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["url", "detail"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("url", &self.url)?;
        if !self.detail.is_unset() {
            map.serialize_entry("detail", &self.detail)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputChatCompletionRequestMessageContentPartImageImageUrl {
    pub fn builder()
    -> GatewayInferenceInputChatCompletionRequestMessageContentPartImageImageUrlBuilder {
        GatewayInferenceInputChatCompletionRequestMessageContentPartImageImageUrlBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002263";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputChatCompletionRequestMessageContentPartImageImageUrlBuilder {
    url: Option<String>,
    detail:
        Optional<GatewayInferenceInputChatCompletionRequestMessageContentPartImageImageUrlDetail>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputChatCompletionRequestMessageContentPartImageImageUrlBuilder {
    pub fn url(mut self, value: String) -> Self {
        self.url = Some(value);
        self
    }
    pub fn detail(
        mut self,
        value: Optional<
            GatewayInferenceInputChatCompletionRequestMessageContentPartImageImageUrlDetail,
        >,
    ) -> Self {
        self.detail = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceInputChatCompletionRequestMessageContentPartImageImageUrl>
    {
        Ok(
            GatewayInferenceInputChatCompletionRequestMessageContentPartImageImageUrl {
                url: self
                    .url
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                detail: self.detail,
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputChatCompletionRequestMessageContentPartImageImageUrl>
    {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputChatCompletionRequestMessageContentPartImageImageUrl::parse(
            value, mode,
        )
    }
}
impl fmt::Debug
    for GatewayInferenceInputChatCompletionRequestMessageContentPartImageImageUrlBuilder
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionRequestMessageContentPartImageImageUrlBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionRequestMessageContentPartImageImageUrl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceInputChatCompletionRequestMessageContentPartImageImageUrl([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s002267`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputChatCompletionRequestMessageContentPartImageImageUrlDetail {
    Auto,
    Low,
    High,
    Unknown(String),
}
impl GatewayInferenceInputChatCompletionRequestMessageContentPartImageImageUrlDetail {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Auto => "auto",
            Self::Low => "low",
            Self::High => "high",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputChatCompletionRequestMessageContentPartImageImageUrlDetail {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de>
    for GatewayInferenceInputChatCompletionRequestMessageContentPartImageImageUrlDetail
{
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "auto" => Self::Auto,
            "low" => Self::Low,
            "high" => Self::High,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug
    for GatewayInferenceInputChatCompletionRequestMessageContentPartImageImageUrlDetail
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionRequestMessageContentPartImageImageUrlDetail([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002262`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputChatCompletionRequestMessageContentPartImageType {
    ImageUrl,
}
impl GatewayInferenceInputChatCompletionRequestMessageContentPartImageType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ImageUrl => "image_url",
        }
    }
}
impl Serialize for GatewayInferenceInputChatCompletionRequestMessageContentPartImageType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de>
    for GatewayInferenceInputChatCompletionRequestMessageContentPartImageType
{
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "image_url" => Ok(Self::ImageUrl),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionRequestMessageContentPartImageType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceInputChatCompletionRequestMessageContentPartImageType([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s002254`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputChatCompletionRequestMessageContentPartText {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputChatCompletionRequestMessageContentPartTextType,
    #[serde(rename = "text")]
    pub text: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputChatCompletionRequestMessageContentPartText {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "text"];
        if self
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
        map.serialize_entry("text", &self.text)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputChatCompletionRequestMessageContentPartText {
    pub fn builder() -> GatewayInferenceInputChatCompletionRequestMessageContentPartTextBuilder {
        GatewayInferenceInputChatCompletionRequestMessageContentPartTextBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002254";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputChatCompletionRequestMessageContentPartTextBuilder {
    r#type: Option<GatewayInferenceInputChatCompletionRequestMessageContentPartTextType>,
    text: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputChatCompletionRequestMessageContentPartTextBuilder {
    pub fn r#type(
        mut self,
        value: GatewayInferenceInputChatCompletionRequestMessageContentPartTextType,
    ) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn text(mut self, value: String) -> Self {
        self.text = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceInputChatCompletionRequestMessageContentPartText> {
        Ok(
            GatewayInferenceInputChatCompletionRequestMessageContentPartText {
                r#type: self
                    .r#type
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                text: self
                    .text
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputChatCompletionRequestMessageContentPartText> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputChatCompletionRequestMessageContentPartText::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionRequestMessageContentPartTextBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceInputChatCompletionRequestMessageContentPartTextBuilder([REDACTED])",
        )
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionRequestMessageContentPartText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionRequestMessageContentPartText([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002257`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputChatCompletionRequestMessageContentPartTextType {
    Text,
}
impl GatewayInferenceInputChatCompletionRequestMessageContentPartTextType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Text => "text",
        }
    }
}
impl Serialize for GatewayInferenceInputChatCompletionRequestMessageContentPartTextType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de>
    for GatewayInferenceInputChatCompletionRequestMessageContentPartTextType
{
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "text" => Ok(Self::Text),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionRequestMessageContentPartTextType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceInputChatCompletionRequestMessageContentPartTextType([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s002232`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputChatCompletionRequestSystemMessage {
    #[serde(rename = "content")]
    pub content: String,
    #[serde(rename = "role")]
    pub role: GatewayInferenceInputChatCompletionRequestSystemMessageRole,
    #[serde(rename = "name", default)]
    pub name: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputChatCompletionRequestSystemMessage {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["content", "role", "name"];
        if self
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
        map.serialize_entry("role", &self.role)?;
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputChatCompletionRequestSystemMessage {
    pub fn builder() -> GatewayInferenceInputChatCompletionRequestSystemMessageBuilder {
        GatewayInferenceInputChatCompletionRequestSystemMessageBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002232";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputChatCompletionRequestSystemMessageBuilder {
    content: Option<String>,
    role: Option<GatewayInferenceInputChatCompletionRequestSystemMessageRole>,
    name: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputChatCompletionRequestSystemMessageBuilder {
    pub fn content(mut self, value: String) -> Self {
        self.content = Some(value);
        self
    }
    pub fn role(
        mut self,
        value: GatewayInferenceInputChatCompletionRequestSystemMessageRole,
    ) -> Self {
        self.role = Some(value);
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
    pub fn build(self) -> crate::Result<GatewayInferenceInputChatCompletionRequestSystemMessage> {
        Ok(GatewayInferenceInputChatCompletionRequestSystemMessage {
            content: self
                .content
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            role: self
                .role
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self.name,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputChatCompletionRequestSystemMessage> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputChatCompletionRequestSystemMessage::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionRequestSystemMessageBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionRequestSystemMessageBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionRequestSystemMessage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionRequestSystemMessage([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002236`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputChatCompletionRequestSystemMessageRole {
    System,
}
impl GatewayInferenceInputChatCompletionRequestSystemMessageRole {
    pub fn as_str(&self) -> &str {
        match self {
            Self::System => "system",
        }
    }
}
impl Serialize for GatewayInferenceInputChatCompletionRequestSystemMessageRole {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputChatCompletionRequestSystemMessageRole {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "system" => Ok(Self::System),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionRequestSystemMessageRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionRequestSystemMessageRole([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002301`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputChatCompletionRequestToolMessage {
    #[serde(rename = "role")]
    pub role: GatewayInferenceInputChatCompletionRequestToolMessageRole,
    #[serde(rename = "content")]
    pub content: String,
    #[serde(rename = "tool_call_id")]
    pub tool_call_id: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputChatCompletionRequestToolMessage {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["role", "content", "tool_call_id"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("role", &self.role)?;
        map.serialize_entry("content", &self.content)?;
        map.serialize_entry("tool_call_id", &self.tool_call_id)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputChatCompletionRequestToolMessage {
    pub fn builder() -> GatewayInferenceInputChatCompletionRequestToolMessageBuilder {
        GatewayInferenceInputChatCompletionRequestToolMessageBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002301";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputChatCompletionRequestToolMessageBuilder {
    role: Option<GatewayInferenceInputChatCompletionRequestToolMessageRole>,
    content: Option<String>,
    tool_call_id: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputChatCompletionRequestToolMessageBuilder {
    pub fn role(
        mut self,
        value: GatewayInferenceInputChatCompletionRequestToolMessageRole,
    ) -> Self {
        self.role = Some(value);
        self
    }
    pub fn content(mut self, value: String) -> Self {
        self.content = Some(value);
        self
    }
    pub fn tool_call_id(mut self, value: String) -> Self {
        self.tool_call_id = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputChatCompletionRequestToolMessage> {
        Ok(GatewayInferenceInputChatCompletionRequestToolMessage {
            role: self
                .role
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            content: self
                .content
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tool_call_id: self
                .tool_call_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputChatCompletionRequestToolMessage> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputChatCompletionRequestToolMessage::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionRequestToolMessageBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionRequestToolMessageBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionRequestToolMessage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionRequestToolMessage([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002304`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputChatCompletionRequestToolMessageRole {
    Tool,
}
impl GatewayInferenceInputChatCompletionRequestToolMessageRole {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Tool => "tool",
        }
    }
}
impl Serialize for GatewayInferenceInputChatCompletionRequestToolMessageRole {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputChatCompletionRequestToolMessageRole {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "tool" => Ok(Self::Tool),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionRequestToolMessageRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionRequestToolMessageRole([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002246`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputChatCompletionRequestUserMessage {
    #[serde(rename = "content")]
    pub content: GatewayInferenceInputChatCompletionRequestUserMessageContent,
    #[serde(rename = "role")]
    pub role: GatewayInferenceInputChatCompletionRequestUserMessageRole,
    #[serde(rename = "name", default)]
    pub name: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputChatCompletionRequestUserMessage {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["content", "role", "name"];
        if self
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
        map.serialize_entry("role", &self.role)?;
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputChatCompletionRequestUserMessage {
    pub fn builder() -> GatewayInferenceInputChatCompletionRequestUserMessageBuilder {
        GatewayInferenceInputChatCompletionRequestUserMessageBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002246";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputChatCompletionRequestUserMessageBuilder {
    content: Option<GatewayInferenceInputChatCompletionRequestUserMessageContent>,
    role: Option<GatewayInferenceInputChatCompletionRequestUserMessageRole>,
    name: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputChatCompletionRequestUserMessageBuilder {
    pub fn content(
        mut self,
        value: GatewayInferenceInputChatCompletionRequestUserMessageContent,
    ) -> Self {
        self.content = Some(value);
        self
    }
    pub fn role(
        mut self,
        value: GatewayInferenceInputChatCompletionRequestUserMessageRole,
    ) -> Self {
        self.role = Some(value);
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
    pub fn build(self) -> crate::Result<GatewayInferenceInputChatCompletionRequestUserMessage> {
        Ok(GatewayInferenceInputChatCompletionRequestUserMessage {
            content: self
                .content
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            role: self
                .role
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self.name,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputChatCompletionRequestUserMessage> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputChatCompletionRequestUserMessage::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionRequestUserMessageBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionRequestUserMessageBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionRequestUserMessage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionRequestUserMessage([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002249`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputChatCompletionRequestUserMessageContent {
    Variant1(String),
    Variant2(Vec<GatewayInferenceInputChatCompletionRequestMessageContentPart>),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputChatCompletionRequestUserMessageContent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionRequestUserMessageContent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002271`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputChatCompletionRequestUserMessageRole {
    User,
}
impl GatewayInferenceInputChatCompletionRequestUserMessageRole {
    pub fn as_str(&self) -> &str {
        match self {
            Self::User => "user",
        }
    }
}
impl Serialize for GatewayInferenceInputChatCompletionRequestUserMessageRole {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputChatCompletionRequestUserMessageRole {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "user" => Ok(Self::User),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionRequestUserMessageRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionRequestUserMessageRole([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002147`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceInputChatCompletionStreamOptions(
    Nullable<GatewayInferenceInputChatCompletionStreamOptionsValueValue>,
);
impl GatewayInferenceInputChatCompletionStreamOptions {
    pub fn new(
        value: Nullable<GatewayInferenceInputChatCompletionStreamOptionsValueValue>,
    ) -> Self {
        Self(value)
    }
    pub fn as_inner(
        &self,
    ) -> &Nullable<GatewayInferenceInputChatCompletionStreamOptionsValueValue> {
        &self.0
    }
    pub fn into_inner(
        self,
    ) -> Nullable<GatewayInferenceInputChatCompletionStreamOptionsValueValue> {
        self.0
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionStreamOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionStreamOptions([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002149`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputChatCompletionStreamOptionsValueValue {
    #[serde(rename = "include_usage", default)]
    pub include_usage: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputChatCompletionStreamOptionsValueValue {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["include_usage"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.include_usage.is_unset() {
            map.serialize_entry("include_usage", &self.include_usage)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputChatCompletionStreamOptionsValueValue {
    pub fn builder() -> GatewayInferenceInputChatCompletionStreamOptionsValueValueBuilder {
        GatewayInferenceInputChatCompletionStreamOptionsValueValueBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002149";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputChatCompletionStreamOptionsValueValueBuilder {
    include_usage: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputChatCompletionStreamOptionsValueValueBuilder {
    pub fn include_usage(mut self, value: Optional<bool>) -> Self {
        self.include_usage = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceInputChatCompletionStreamOptionsValueValue> {
        Ok(GatewayInferenceInputChatCompletionStreamOptionsValueValue {
            include_usage: self.include_usage,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputChatCompletionStreamOptionsValueValue> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputChatCompletionStreamOptionsValueValue::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionStreamOptionsValueValueBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionStreamOptionsValueValueBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionStreamOptionsValueValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionStreamOptionsValueValue([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002429`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputChatCompletionTool {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputChatCompletionToolType,
    #[serde(rename = "function")]
    pub function: GatewayInferenceInputFunctionObject,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputChatCompletionTool {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "function"];
        if self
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
        map.serialize_entry("function", &self.function)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputChatCompletionTool {
    pub fn builder() -> GatewayInferenceInputChatCompletionToolBuilder {
        GatewayInferenceInputChatCompletionToolBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002429";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputChatCompletionToolBuilder {
    r#type: Option<GatewayInferenceInputChatCompletionToolType>,
    function: Option<GatewayInferenceInputFunctionObject>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputChatCompletionToolBuilder {
    pub fn r#type(mut self, value: GatewayInferenceInputChatCompletionToolType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn function(mut self, value: GatewayInferenceInputFunctionObject) -> Self {
        self.function = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputChatCompletionTool> {
        Ok(GatewayInferenceInputChatCompletionTool {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            function: self
                .function
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputChatCompletionTool> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputChatCompletionTool::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionToolBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionToolBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionTool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionTool([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002447`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputChatCompletionToolChoiceOption {
    Variant1(GatewayInferenceInputChatCompletionToolChoiceOptionVariant1),
    Variant2(GatewayInferenceInputChatCompletionNamedToolChoice),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputChatCompletionToolChoiceOption {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionToolChoiceOption([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002449`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputChatCompletionToolChoiceOptionVariant1 {
    None,
    Auto,
    Required,
    Unknown(String),
}
impl GatewayInferenceInputChatCompletionToolChoiceOptionVariant1 {
    pub fn as_str(&self) -> &str {
        match self {
            Self::None => "none",
            Self::Auto => "auto",
            Self::Required => "required",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputChatCompletionToolChoiceOptionVariant1 {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputChatCompletionToolChoiceOptionVariant1 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "none" => Self::None,
            "auto" => Self::Auto,
            "required" => Self::Required,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionToolChoiceOptionVariant1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionToolChoiceOptionVariant1([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002432`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputChatCompletionToolType {
    Function,
}
impl GatewayInferenceInputChatCompletionToolType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Function => "function",
        }
    }
}
impl Serialize for GatewayInferenceInputChatCompletionToolType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputChatCompletionToolType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "function" => Ok(Self::Function),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputChatCompletionToolType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChatCompletionToolType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005557`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputChunkingStrategyRequestParam {
    Variant1(GatewayInferenceInputAutoChunkingStrategyRequestParam),
    Variant2(GatewayInferenceInputStaticChunkingStrategyRequestParam),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputChunkingStrategyRequestParam {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputChunkingStrategyRequestParam([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003719`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputClick {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputClickType,
    #[serde(rename = "button")]
    pub button: GatewayInferenceInputClickButton,
    #[serde(rename = "x")]
    pub x: FiniteNumber,
    #[serde(rename = "y")]
    pub y: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputClick {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "button", "x", "y"];
        if self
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
        map.serialize_entry("button", &self.button)?;
        map.serialize_entry("x", &self.x)?;
        map.serialize_entry("y", &self.y)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputClick {
    pub fn builder() -> GatewayInferenceInputClickBuilder {
        GatewayInferenceInputClickBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003719";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputClickBuilder {
    r#type: Option<GatewayInferenceInputClickType>,
    button: Option<GatewayInferenceInputClickButton>,
    x: Option<FiniteNumber>,
    y: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputClickBuilder {
    pub fn r#type(mut self, value: GatewayInferenceInputClickType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn button(mut self, value: GatewayInferenceInputClickButton) -> Self {
        self.button = Some(value);
        self
    }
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
    pub fn build(self) -> crate::Result<GatewayInferenceInputClick> {
        Ok(GatewayInferenceInputClick {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            button: self
                .button
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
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
    ) -> crate::Result<GatewayInferenceInputClick> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputClick::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputClickBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputClickBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputClick {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputClick([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003723`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputClickButton {
    Left,
    Right,
    Wheel,
    Back,
    Forward,
    Unknown(String),
}
impl GatewayInferenceInputClickButton {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
            Self::Wheel => "wheel",
            Self::Back => "back",
            Self::Forward => "forward",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputClickButton {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputClickButton {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "left" => Self::Left,
            "right" => Self::Right,
            "wheel" => Self::Wheel,
            "back" => Self::Back,
            "forward" => Self::Forward,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputClickButton {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputClickButton([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003722`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputClickType {
    Click,
}
impl GatewayInferenceInputClickType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Click => "click",
        }
    }
}
impl Serialize for GatewayInferenceInputClickType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputClickType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "click" => Ok(Self::Click),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputClickType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputClickType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003458`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputComparisonFilter {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputComparisonFilterType,
    #[serde(rename = "key")]
    pub key: String,
    #[serde(rename = "value")]
    pub value: GatewayInferenceInputComparisonFilterValue,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputComparisonFilter {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "key", "value"];
        if self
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
        map.serialize_entry("key", &self.key)?;
        map.serialize_entry("value", &self.value)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputComparisonFilter {
    pub fn builder() -> GatewayInferenceInputComparisonFilterBuilder {
        GatewayInferenceInputComparisonFilterBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003458";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputComparisonFilterBuilder {
    r#type: Option<GatewayInferenceInputComparisonFilterType>,
    key: Option<String>,
    value: Option<GatewayInferenceInputComparisonFilterValue>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputComparisonFilterBuilder {
    pub fn r#type(mut self, value: GatewayInferenceInputComparisonFilterType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn key(mut self, value: String) -> Self {
        self.key = Some(value);
        self
    }
    pub fn value(mut self, value: GatewayInferenceInputComparisonFilterValue) -> Self {
        self.value = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputComparisonFilter> {
        Ok(GatewayInferenceInputComparisonFilter {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            key: self
                .key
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
    ) -> crate::Result<GatewayInferenceInputComparisonFilter> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputComparisonFilter::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputComparisonFilterBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputComparisonFilterBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputComparisonFilter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputComparisonFilter([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003461`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputComparisonFilterType {
    Eq,
    Ne,
    Gt,
    Gte,
    Lt,
    Lte,
    Unknown(String),
}
impl GatewayInferenceInputComparisonFilterType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Eq => "eq",
            Self::Ne => "ne",
            Self::Gt => "gt",
            Self::Gte => "gte",
            Self::Lt => "lt",
            Self::Lte => "lte",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputComparisonFilterType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputComparisonFilterType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "eq" => Self::Eq,
            "ne" => Self::Ne,
            "gt" => Self::Gt,
            "gte" => Self::Gte,
            "lt" => Self::Lt,
            "lte" => Self::Lte,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputComparisonFilterType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputComparisonFilterType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003469`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputComparisonFilterValue {
    Variant1(String),
    Variant2(GatewayInferenceInputComparisonFilterValueVariant2),
    Variant3(bool),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputComparisonFilterValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputComparisonFilterValue([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003471`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize)]
#[serde(transparent)]
pub struct GatewayInferenceInputComparisonFilterValueVariant2(FiniteNumber);
impl GatewayInferenceInputComparisonFilterValueVariant2 {
    pub fn new(value: FiniteNumber) -> crate::Result<Self> {
        crate::validation::parse(
            "s003471",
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
impl<'de> Deserialize<'de> for GatewayInferenceInputComparisonFilterValueVariant2 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = FiniteNumber::deserialize(d)?;
        Self::new(value).map_err(|_| serde::de::Error::custom("number contract mismatch"))
    }
}
impl fmt::Debug for GatewayInferenceInputComparisonFilterValueVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputComparisonFilterValueVariant2([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003473`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCompoundFilter {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputCompoundFilterType,
    #[serde(rename = "filters")]
    pub filters: Vec<GatewayInferenceInputCompoundFilterFiltersItem>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputCompoundFilter {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "filters"];
        if self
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
        map.serialize_entry("filters", &self.filters)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputCompoundFilter {
    pub fn builder() -> GatewayInferenceInputCompoundFilterBuilder {
        GatewayInferenceInputCompoundFilterBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003473";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCompoundFilterBuilder {
    r#type: Option<GatewayInferenceInputCompoundFilterType>,
    filters: Option<Vec<GatewayInferenceInputCompoundFilterFiltersItem>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputCompoundFilterBuilder {
    pub fn r#type(mut self, value: GatewayInferenceInputCompoundFilterType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn filters(mut self, value: Vec<GatewayInferenceInputCompoundFilterFiltersItem>) -> Self {
        self.filters = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputCompoundFilter> {
        Ok(GatewayInferenceInputCompoundFilter {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            filters: self
                .filters
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputCompoundFilter> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCompoundFilter::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCompoundFilterBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCompoundFilterBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCompoundFilter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCompoundFilter([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003480`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputCompoundFilterFiltersItem {
    Variant1(GatewayInferenceInputComparisonFilter),
    Variant2(GatewayInferenceInputCompoundFilterFiltersItemVariant2),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputCompoundFilterFiltersItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCompoundFilterFiltersItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003481`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceInputCompoundFilterFiltersItemVariant2(
    Intersection<GatewayInferenceInputCompoundFilterFiltersItemVariant2Left, GatewayJsonObject>,
);
impl GatewayInferenceInputCompoundFilterFiltersItemVariant2 {
    pub fn new(
        left: GatewayInferenceInputCompoundFilterFiltersItemVariant2Left,
        right: GatewayJsonObject,
    ) -> crate::Result<Self> {
        Intersection::new(left, right).map(Self)
    }
    pub fn left(&self) -> &GatewayInferenceInputCompoundFilterFiltersItemVariant2Left {
        self.0.left()
    }
    pub fn right(&self) -> &GatewayJsonObject {
        self.0.right()
    }
}
impl fmt::Debug for GatewayInferenceInputCompoundFilterFiltersItemVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCompoundFilterFiltersItemVariant2([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003482`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCompoundFilterFiltersItemVariant2Left {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputCompoundFilterFiltersItemVariant2Left {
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
impl GatewayInferenceInputCompoundFilterFiltersItemVariant2Left {
    pub fn builder() -> GatewayInferenceInputCompoundFilterFiltersItemVariant2LeftBuilder {
        GatewayInferenceInputCompoundFilterFiltersItemVariant2LeftBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003482";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCompoundFilterFiltersItemVariant2LeftBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputCompoundFilterFiltersItemVariant2LeftBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceInputCompoundFilterFiltersItemVariant2Left> {
        Ok(GatewayInferenceInputCompoundFilterFiltersItemVariant2Left {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputCompoundFilterFiltersItemVariant2Left> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCompoundFilterFiltersItemVariant2Left::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCompoundFilterFiltersItemVariant2LeftBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCompoundFilterFiltersItemVariant2LeftBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCompoundFilterFiltersItemVariant2Left {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCompoundFilterFiltersItemVariant2Left([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003476`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputCompoundFilterType {
    And,
    Or,
    Unknown(String),
}
impl GatewayInferenceInputCompoundFilterType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::And => "and",
            Self::Or => "or",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputCompoundFilterType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputCompoundFilterType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "and" => Self::And,
            "or" => Self::Or,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputCompoundFilterType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCompoundFilterType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003717`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputComputerAction {
    Variant1(GatewayInferenceInputClick),
    Variant2(GatewayInferenceInputDoubleClick),
    Variant3(GatewayInferenceInputDrag),
    Variant4(GatewayInferenceInputKeyPress),
    Variant5(GatewayInferenceInputMove),
    Variant6(GatewayInferenceInputScreenshot),
    Variant7(GatewayInferenceInputScroll),
    Variant8(GatewayInferenceInputType),
    Variant9(GatewayInferenceInputWait),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputComputerAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputComputerAction([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003800`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputComputerScreenshotImage {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputComputerScreenshotImageType,
    #[serde(rename = "image_url", default)]
    pub image_url: Optional<String>,
    #[serde(rename = "file_id", default)]
    pub file_id: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputComputerScreenshotImage {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "image_url", "file_id"];
        if self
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
        if !self.image_url.is_unset() {
            map.serialize_entry("image_url", &self.image_url)?;
        }
        if !self.file_id.is_unset() {
            map.serialize_entry("file_id", &self.file_id)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputComputerScreenshotImage {
    pub fn builder() -> GatewayInferenceInputComputerScreenshotImageBuilder {
        GatewayInferenceInputComputerScreenshotImageBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003800";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputComputerScreenshotImageBuilder {
    r#type: Option<GatewayInferenceInputComputerScreenshotImageType>,
    image_url: Optional<String>,
    file_id: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputComputerScreenshotImageBuilder {
    pub fn r#type(mut self, value: GatewayInferenceInputComputerScreenshotImageType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn image_url(mut self, value: Optional<String>) -> Self {
        self.image_url = value;
        self
    }
    pub fn file_id(mut self, value: Optional<String>) -> Self {
        self.file_id = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputComputerScreenshotImage> {
        Ok(GatewayInferenceInputComputerScreenshotImage {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            image_url: self.image_url,
            file_id: self.file_id,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputComputerScreenshotImage> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputComputerScreenshotImage::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputComputerScreenshotImageBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputComputerScreenshotImageBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputComputerScreenshotImage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputComputerScreenshotImage([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003803`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputComputerScreenshotImageType {
    ComputerScreenshot,
}
impl GatewayInferenceInputComputerScreenshotImageType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ComputerScreenshot => "computer_screenshot",
        }
    }
}
impl Serialize for GatewayInferenceInputComputerScreenshotImageType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputComputerScreenshotImageType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "computer_screenshot" => Ok(Self::ComputerScreenshot),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputComputerScreenshotImageType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputComputerScreenshotImageType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003503`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputComputerTool {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputComputerToolType,
    #[serde(rename = "display_width")]
    pub display_width: FiniteNumber,
    #[serde(rename = "display_height")]
    pub display_height: FiniteNumber,
    #[serde(rename = "environment")]
    pub environment: GatewayInferenceInputComputerToolEnvironment,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputComputerTool {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "display_width", "display_height", "environment"];
        if self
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
        map.serialize_entry("display_width", &self.display_width)?;
        map.serialize_entry("display_height", &self.display_height)?;
        map.serialize_entry("environment", &self.environment)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputComputerTool {
    pub fn builder() -> GatewayInferenceInputComputerToolBuilder {
        GatewayInferenceInputComputerToolBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003503";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputComputerToolBuilder {
    r#type: Option<GatewayInferenceInputComputerToolType>,
    display_width: Option<FiniteNumber>,
    display_height: Option<FiniteNumber>,
    environment: Option<GatewayInferenceInputComputerToolEnvironment>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputComputerToolBuilder {
    pub fn r#type(mut self, value: GatewayInferenceInputComputerToolType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn display_width(mut self, value: FiniteNumber) -> Self {
        self.display_width = Some(value);
        self
    }
    pub fn display_height(mut self, value: FiniteNumber) -> Self {
        self.display_height = Some(value);
        self
    }
    pub fn environment(mut self, value: GatewayInferenceInputComputerToolEnvironment) -> Self {
        self.environment = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputComputerTool> {
        Ok(GatewayInferenceInputComputerTool {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            display_width: self
                .display_width
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            display_height: self
                .display_height
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            environment: self
                .environment
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputComputerTool> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputComputerTool::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputComputerToolBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputComputerToolBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputComputerTool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputComputerTool([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003711`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputComputerToolCall {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputComputerToolCallType,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "call_id")]
    pub call_id: String,
    #[serde(rename = "action")]
    pub action: GatewayInferenceInputComputerAction,
    #[serde(rename = "pending_safety_checks")]
    pub pending_safety_checks: Vec<GatewayInferenceInputComputerToolCallSafetyCheck>,
    #[serde(rename = "status")]
    pub status: GatewayInferenceInputComputerToolCallStatus,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputComputerToolCall {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "type",
            "id",
            "call_id",
            "action",
            "pending_safety_checks",
            "status",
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
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("call_id", &self.call_id)?;
        map.serialize_entry("action", &self.action)?;
        map.serialize_entry("pending_safety_checks", &self.pending_safety_checks)?;
        map.serialize_entry("status", &self.status)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputComputerToolCall {
    pub fn builder() -> GatewayInferenceInputComputerToolCallBuilder {
        GatewayInferenceInputComputerToolCallBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003711";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputComputerToolCallBuilder {
    r#type: Option<GatewayInferenceInputComputerToolCallType>,
    id: Option<String>,
    call_id: Option<String>,
    action: Option<GatewayInferenceInputComputerAction>,
    pending_safety_checks: Option<Vec<GatewayInferenceInputComputerToolCallSafetyCheck>>,
    status: Option<GatewayInferenceInputComputerToolCallStatus>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputComputerToolCallBuilder {
    pub fn r#type(mut self, value: GatewayInferenceInputComputerToolCallType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn call_id(mut self, value: String) -> Self {
        self.call_id = Some(value);
        self
    }
    pub fn action(mut self, value: GatewayInferenceInputComputerAction) -> Self {
        self.action = Some(value);
        self
    }
    pub fn pending_safety_checks(
        mut self,
        value: Vec<GatewayInferenceInputComputerToolCallSafetyCheck>,
    ) -> Self {
        self.pending_safety_checks = Some(value);
        self
    }
    pub fn status(mut self, value: GatewayInferenceInputComputerToolCallStatus) -> Self {
        self.status = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputComputerToolCall> {
        Ok(GatewayInferenceInputComputerToolCall {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            call_id: self
                .call_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            action: self
                .action
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            pending_safety_checks: self
                .pending_safety_checks
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputComputerToolCall> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputComputerToolCall::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputComputerToolCallBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputComputerToolCallBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputComputerToolCall {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputComputerToolCall([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003791`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputComputerToolCallOutput {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputComputerToolCallOutputType,
    #[serde(rename = "id", default)]
    pub id: Optional<String>,
    #[serde(rename = "call_id")]
    pub call_id: String,
    #[serde(rename = "acknowledged_safety_checks", default)]
    pub acknowledged_safety_checks: Optional<Vec<GatewayInferenceInputComputerToolCallSafetyCheck>>,
    #[serde(rename = "output")]
    pub output: GatewayInferenceInputComputerScreenshotImage,
    #[serde(rename = "status", default)]
    pub status: Optional<GatewayInferenceInputComputerToolCallOutputStatus>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputComputerToolCallOutput {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "type",
            "id",
            "call_id",
            "acknowledged_safety_checks",
            "output",
            "status",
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
        map.serialize_entry("type", &self.r#type)?;
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        map.serialize_entry("call_id", &self.call_id)?;
        if !self.acknowledged_safety_checks.is_unset() {
            map.serialize_entry(
                "acknowledged_safety_checks",
                &self.acknowledged_safety_checks,
            )?;
        }
        map.serialize_entry("output", &self.output)?;
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputComputerToolCallOutput {
    pub fn builder() -> GatewayInferenceInputComputerToolCallOutputBuilder {
        GatewayInferenceInputComputerToolCallOutputBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003791";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputComputerToolCallOutputBuilder {
    r#type: Option<GatewayInferenceInputComputerToolCallOutputType>,
    id: Optional<String>,
    call_id: Option<String>,
    acknowledged_safety_checks: Optional<Vec<GatewayInferenceInputComputerToolCallSafetyCheck>>,
    output: Option<GatewayInferenceInputComputerScreenshotImage>,
    status: Optional<GatewayInferenceInputComputerToolCallOutputStatus>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputComputerToolCallOutputBuilder {
    pub fn r#type(mut self, value: GatewayInferenceInputComputerToolCallOutputType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn id(mut self, value: Optional<String>) -> Self {
        self.id = value;
        self
    }
    pub fn call_id(mut self, value: String) -> Self {
        self.call_id = Some(value);
        self
    }
    pub fn acknowledged_safety_checks(
        mut self,
        value: Optional<Vec<GatewayInferenceInputComputerToolCallSafetyCheck>>,
    ) -> Self {
        self.acknowledged_safety_checks = value;
        self
    }
    pub fn output(mut self, value: GatewayInferenceInputComputerScreenshotImage) -> Self {
        self.output = Some(value);
        self
    }
    pub fn status(
        mut self,
        value: Optional<GatewayInferenceInputComputerToolCallOutputStatus>,
    ) -> Self {
        self.status = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputComputerToolCallOutput> {
        Ok(GatewayInferenceInputComputerToolCallOutput {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            id: self.id,
            call_id: self
                .call_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            acknowledged_safety_checks: self.acknowledged_safety_checks,
            output: self
                .output
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self.status,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputComputerToolCallOutput> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputComputerToolCallOutput::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputComputerToolCallOutputBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputComputerToolCallOutputBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputComputerToolCallOutput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputComputerToolCallOutput([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003809`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputComputerToolCallOutputStatus {
    InProgress,
    Completed,
    Incomplete,
    Unknown(String),
}
impl GatewayInferenceInputComputerToolCallOutputStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::InProgress => "in_progress",
            Self::Completed => "completed",
            Self::Incomplete => "incomplete",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputComputerToolCallOutputStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputComputerToolCallOutputStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "in_progress" => Self::InProgress,
            "completed" => Self::Completed,
            "incomplete" => Self::Incomplete,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputComputerToolCallOutputStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputComputerToolCallOutputStatus([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003794`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputComputerToolCallOutputType {
    ComputerCallOutput,
}
impl GatewayInferenceInputComputerToolCallOutputType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ComputerCallOutput => "computer_call_output",
        }
    }
}
impl Serialize for GatewayInferenceInputComputerToolCallOutputType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputComputerToolCallOutputType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "computer_call_output" => Ok(Self::ComputerCallOutput),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputComputerToolCallOutputType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputComputerToolCallOutputType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003781`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputComputerToolCallSafetyCheck {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "code")]
    pub code: String,
    #[serde(rename = "message")]
    pub message: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputComputerToolCallSafetyCheck {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "code", "message"];
        if self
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
        map.serialize_entry("code", &self.code)?;
        map.serialize_entry("message", &self.message)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputComputerToolCallSafetyCheck {
    pub fn builder() -> GatewayInferenceInputComputerToolCallSafetyCheckBuilder {
        GatewayInferenceInputComputerToolCallSafetyCheckBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003781";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputComputerToolCallSafetyCheckBuilder {
    id: Option<String>,
    code: Option<String>,
    message: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputComputerToolCallSafetyCheckBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn code(mut self, value: String) -> Self {
        self.code = Some(value);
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
    pub fn build(self) -> crate::Result<GatewayInferenceInputComputerToolCallSafetyCheck> {
        Ok(GatewayInferenceInputComputerToolCallSafetyCheck {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            code: self
                .code
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            message: self
                .message
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputComputerToolCallSafetyCheck> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputComputerToolCallSafetyCheck::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputComputerToolCallSafetyCheckBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputComputerToolCallSafetyCheckBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputComputerToolCallSafetyCheck {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputComputerToolCallSafetyCheck([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003787`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputComputerToolCallStatus {
    InProgress,
    Completed,
    Incomplete,
    Unknown(String),
}
impl GatewayInferenceInputComputerToolCallStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::InProgress => "in_progress",
            Self::Completed => "completed",
            Self::Incomplete => "incomplete",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputComputerToolCallStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputComputerToolCallStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "in_progress" => Self::InProgress,
            "completed" => Self::Completed,
            "incomplete" => Self::Incomplete,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputComputerToolCallStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputComputerToolCallStatus([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003714`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputComputerToolCallType {
    ComputerCall,
}
impl GatewayInferenceInputComputerToolCallType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ComputerCall => "computer_call",
        }
    }
}
impl Serialize for GatewayInferenceInputComputerToolCallType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputComputerToolCallType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "computer_call" => Ok(Self::ComputerCall),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputComputerToolCallType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputComputerToolCallType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003509`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputComputerToolEnvironment {
    Mac,
    Windows,
    Ubuntu,
    Browser,
    Unknown(String),
}
impl GatewayInferenceInputComputerToolEnvironment {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Mac => "mac",
            Self::Windows => "windows",
            Self::Ubuntu => "ubuntu",
            Self::Browser => "browser",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputComputerToolEnvironment {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputComputerToolEnvironment {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "mac" => Self::Mac,
            "windows" => Self::Windows,
            "ubuntu" => Self::Ubuntu,
            "browser" => Self::Browser,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputComputerToolEnvironment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputComputerToolEnvironment([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003506`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputComputerToolType {
    ComputerUsePreview,
}
impl GatewayInferenceInputComputerToolType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ComputerUsePreview => "computer_use_preview",
        }
    }
}
impl Serialize for GatewayInferenceInputComputerToolType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputComputerToolType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "computer_use_preview" => Ok(Self::ComputerUsePreview),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputComputerToolType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputComputerToolType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005296`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputContent {
    Variant1(GatewayInferenceInputText),
    Variant2(GatewayInferenceInputImage),
    Variant3(GatewayInferenceInputFile),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputContent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputContent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003742`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCoordinate {
    #[serde(rename = "x")]
    pub x: FiniteNumber,
    #[serde(rename = "y")]
    pub y: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputCoordinate {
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
impl GatewayInferenceInputCoordinate {
    pub fn builder() -> GatewayInferenceInputCoordinateBuilder {
        GatewayInferenceInputCoordinateBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003742";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCoordinateBuilder {
    x: Option<FiniteNumber>,
    y: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputCoordinateBuilder {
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
    pub fn build(self) -> crate::Result<GatewayInferenceInputCoordinate> {
        Ok(GatewayInferenceInputCoordinate {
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
    ) -> crate::Result<GatewayInferenceInputCoordinate> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCoordinate::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCoordinateBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCoordinateBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCoordinate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCoordinate([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005611`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateBatchRequest {
    Variant1(GatewayInferenceInputOpenAIBatchJob),
    Variant2(GatewayInferenceInputBedrockBatchJob),
    Variant3(GatewayInferenceInputVertexBatchJob),
    Variant4(GatewayInferenceInputPortkeyBatchJob),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputCreateBatchRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateBatchRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003231`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCreateChatCompletionRequest {
    #[serde(rename = "messages")]
    pub messages: Vec<GatewayInferenceInputChatCompletionRequestMessage>,
    #[serde(rename = "model")]
    pub model: GatewayInferenceInputCreateChatCompletionRequestModel,
    #[serde(rename = "frequency_penalty", default)]
    pub frequency_penalty: Patch<FiniteNumber>,
    #[serde(rename = "logit_bias", default)]
    pub logit_bias: Patch<GatewayInferenceInputCreateChatCompletionRequestLogitBias>,
    #[serde(rename = "logprobs", default)]
    pub logprobs: Patch<bool>,
    #[serde(rename = "top_logprobs", default)]
    pub top_logprobs: Patch<FiniteNumber>,
    #[serde(rename = "max_tokens", default)]
    pub max_tokens: Patch<FiniteNumber>,
    #[serde(rename = "max_completion_tokens", default)]
    pub max_completion_tokens: Patch<FiniteNumber>,
    #[serde(rename = "n", default)]
    pub n: Patch<FiniteNumber>,
    #[serde(rename = "presence_penalty", default)]
    pub presence_penalty: Patch<FiniteNumber>,
    #[serde(rename = "response_format", default)]
    pub response_format: Optional<GatewayInferenceInputCreateChatCompletionRequestResponseFormat>,
    #[serde(rename = "seed", default)]
    pub seed: Patch<FiniteNumber>,
    #[serde(rename = "stop", default)]
    pub stop: Patch<GatewayInferenceInputCreateChatCompletionRequestStop>,
    #[serde(rename = "stream", default)]
    pub stream: Patch<bool>,
    #[serde(rename = "stream_options", default)]
    pub stream_options: Patch<GatewayInferenceInputChatCompletionStreamOptions>,
    #[serde(rename = "thinking", default)]
    pub thinking: Patch<GatewayInferenceInputCreateChatCompletionRequestThinking>,
    #[serde(rename = "temperature", default)]
    pub temperature: Patch<FiniteNumber>,
    #[serde(rename = "top_p", default)]
    pub top_p: Patch<FiniteNumber>,
    #[serde(rename = "tools", default)]
    pub tools: Optional<Vec<GatewayInferenceInputChatCompletionTool>>,
    #[serde(rename = "tool_choice", default)]
    pub tool_choice: Optional<GatewayInferenceInputChatCompletionToolChoiceOption>,
    #[serde(rename = "parallel_tool_calls", default)]
    pub parallel_tool_calls: Optional<GatewayInferenceInputParallelToolCalls>,
    #[serde(rename = "user", default)]
    pub user: Optional<String>,
    #[serde(rename = "function_call", default)]
    pub function_call: Optional<GatewayInferenceInputCreateChatCompletionRequestFunctionCall>,
    #[serde(rename = "functions", default)]
    pub functions: Optional<Vec<GatewayInferenceInputChatCompletionFunctions>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputCreateChatCompletionRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "messages",
            "model",
            "frequency_penalty",
            "logit_bias",
            "logprobs",
            "top_logprobs",
            "max_tokens",
            "max_completion_tokens",
            "n",
            "presence_penalty",
            "response_format",
            "seed",
            "stop",
            "stream",
            "stream_options",
            "thinking",
            "temperature",
            "top_p",
            "tools",
            "tool_choice",
            "parallel_tool_calls",
            "user",
            "function_call",
            "functions",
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
        map.serialize_entry("messages", &self.messages)?;
        map.serialize_entry("model", &self.model)?;
        if !self.frequency_penalty.is_unset() {
            map.serialize_entry("frequency_penalty", &self.frequency_penalty)?;
        }
        if !self.logit_bias.is_unset() {
            map.serialize_entry("logit_bias", &self.logit_bias)?;
        }
        if !self.logprobs.is_unset() {
            map.serialize_entry("logprobs", &self.logprobs)?;
        }
        if !self.top_logprobs.is_unset() {
            map.serialize_entry("top_logprobs", &self.top_logprobs)?;
        }
        if !self.max_tokens.is_unset() {
            map.serialize_entry("max_tokens", &self.max_tokens)?;
        }
        if !self.max_completion_tokens.is_unset() {
            map.serialize_entry("max_completion_tokens", &self.max_completion_tokens)?;
        }
        if !self.n.is_unset() {
            map.serialize_entry("n", &self.n)?;
        }
        if !self.presence_penalty.is_unset() {
            map.serialize_entry("presence_penalty", &self.presence_penalty)?;
        }
        if !self.response_format.is_unset() {
            map.serialize_entry("response_format", &self.response_format)?;
        }
        if !self.seed.is_unset() {
            map.serialize_entry("seed", &self.seed)?;
        }
        if !self.stop.is_unset() {
            map.serialize_entry("stop", &self.stop)?;
        }
        if !self.stream.is_unset() {
            map.serialize_entry("stream", &self.stream)?;
        }
        if !self.stream_options.is_unset() {
            map.serialize_entry("stream_options", &self.stream_options)?;
        }
        if !self.thinking.is_unset() {
            map.serialize_entry("thinking", &self.thinking)?;
        }
        if !self.temperature.is_unset() {
            map.serialize_entry("temperature", &self.temperature)?;
        }
        if !self.top_p.is_unset() {
            map.serialize_entry("top_p", &self.top_p)?;
        }
        if !self.tools.is_unset() {
            map.serialize_entry("tools", &self.tools)?;
        }
        if !self.tool_choice.is_unset() {
            map.serialize_entry("tool_choice", &self.tool_choice)?;
        }
        if !self.parallel_tool_calls.is_unset() {
            map.serialize_entry("parallel_tool_calls", &self.parallel_tool_calls)?;
        }
        if !self.user.is_unset() {
            map.serialize_entry("user", &self.user)?;
        }
        if !self.function_call.is_unset() {
            map.serialize_entry("function_call", &self.function_call)?;
        }
        if !self.functions.is_unset() {
            map.serialize_entry("functions", &self.functions)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputCreateChatCompletionRequest {
    pub fn builder() -> GatewayInferenceInputCreateChatCompletionRequestBuilder {
        GatewayInferenceInputCreateChatCompletionRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003231";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCreateChatCompletionRequestBuilder {
    messages: Option<Vec<GatewayInferenceInputChatCompletionRequestMessage>>,
    model: Option<GatewayInferenceInputCreateChatCompletionRequestModel>,
    frequency_penalty: Patch<FiniteNumber>,
    logit_bias: Patch<GatewayInferenceInputCreateChatCompletionRequestLogitBias>,
    logprobs: Patch<bool>,
    top_logprobs: Patch<FiniteNumber>,
    max_tokens: Patch<FiniteNumber>,
    max_completion_tokens: Patch<FiniteNumber>,
    n: Patch<FiniteNumber>,
    presence_penalty: Patch<FiniteNumber>,
    response_format: Optional<GatewayInferenceInputCreateChatCompletionRequestResponseFormat>,
    seed: Patch<FiniteNumber>,
    stop: Patch<GatewayInferenceInputCreateChatCompletionRequestStop>,
    stream: Patch<bool>,
    stream_options: Patch<GatewayInferenceInputChatCompletionStreamOptions>,
    thinking: Patch<GatewayInferenceInputCreateChatCompletionRequestThinking>,
    temperature: Patch<FiniteNumber>,
    top_p: Patch<FiniteNumber>,
    tools: Optional<Vec<GatewayInferenceInputChatCompletionTool>>,
    tool_choice: Optional<GatewayInferenceInputChatCompletionToolChoiceOption>,
    parallel_tool_calls: Optional<GatewayInferenceInputParallelToolCalls>,
    user: Optional<String>,
    function_call: Optional<GatewayInferenceInputCreateChatCompletionRequestFunctionCall>,
    functions: Optional<Vec<GatewayInferenceInputChatCompletionFunctions>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputCreateChatCompletionRequestBuilder {
    pub fn messages(
        mut self,
        value: Vec<GatewayInferenceInputChatCompletionRequestMessage>,
    ) -> Self {
        self.messages = Some(value);
        self
    }
    pub fn model(mut self, value: GatewayInferenceInputCreateChatCompletionRequestModel) -> Self {
        self.model = Some(value);
        self
    }
    pub fn frequency_penalty(mut self, value: Patch<FiniteNumber>) -> Self {
        self.frequency_penalty = value;
        self
    }
    pub fn logit_bias(
        mut self,
        value: Patch<GatewayInferenceInputCreateChatCompletionRequestLogitBias>,
    ) -> Self {
        self.logit_bias = value;
        self
    }
    pub fn logprobs(mut self, value: Patch<bool>) -> Self {
        self.logprobs = value;
        self
    }
    pub fn top_logprobs(mut self, value: Patch<FiniteNumber>) -> Self {
        self.top_logprobs = value;
        self
    }
    pub fn max_tokens(mut self, value: Patch<FiniteNumber>) -> Self {
        self.max_tokens = value;
        self
    }
    pub fn max_completion_tokens(mut self, value: Patch<FiniteNumber>) -> Self {
        self.max_completion_tokens = value;
        self
    }
    pub fn n(mut self, value: Patch<FiniteNumber>) -> Self {
        self.n = value;
        self
    }
    pub fn presence_penalty(mut self, value: Patch<FiniteNumber>) -> Self {
        self.presence_penalty = value;
        self
    }
    pub fn response_format(
        mut self,
        value: Optional<GatewayInferenceInputCreateChatCompletionRequestResponseFormat>,
    ) -> Self {
        self.response_format = value;
        self
    }
    pub fn seed(mut self, value: Patch<FiniteNumber>) -> Self {
        self.seed = value;
        self
    }
    pub fn stop(
        mut self,
        value: Patch<GatewayInferenceInputCreateChatCompletionRequestStop>,
    ) -> Self {
        self.stop = value;
        self
    }
    pub fn stream(mut self, value: Patch<bool>) -> Self {
        self.stream = value;
        self
    }
    pub fn stream_options(
        mut self,
        value: Patch<GatewayInferenceInputChatCompletionStreamOptions>,
    ) -> Self {
        self.stream_options = value;
        self
    }
    pub fn thinking(
        mut self,
        value: Patch<GatewayInferenceInputCreateChatCompletionRequestThinking>,
    ) -> Self {
        self.thinking = value;
        self
    }
    pub fn temperature(mut self, value: Patch<FiniteNumber>) -> Self {
        self.temperature = value;
        self
    }
    pub fn top_p(mut self, value: Patch<FiniteNumber>) -> Self {
        self.top_p = value;
        self
    }
    pub fn tools(mut self, value: Optional<Vec<GatewayInferenceInputChatCompletionTool>>) -> Self {
        self.tools = value;
        self
    }
    pub fn tool_choice(
        mut self,
        value: Optional<GatewayInferenceInputChatCompletionToolChoiceOption>,
    ) -> Self {
        self.tool_choice = value;
        self
    }
    pub fn parallel_tool_calls(
        mut self,
        value: Optional<GatewayInferenceInputParallelToolCalls>,
    ) -> Self {
        self.parallel_tool_calls = value;
        self
    }
    pub fn user(mut self, value: Optional<String>) -> Self {
        self.user = value;
        self
    }
    pub fn function_call(
        mut self,
        value: Optional<GatewayInferenceInputCreateChatCompletionRequestFunctionCall>,
    ) -> Self {
        self.function_call = value;
        self
    }
    pub fn functions(
        mut self,
        value: Optional<Vec<GatewayInferenceInputChatCompletionFunctions>>,
    ) -> Self {
        self.functions = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputCreateChatCompletionRequest> {
        Ok(GatewayInferenceInputCreateChatCompletionRequest {
            messages: self
                .messages
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            model: self
                .model
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            frequency_penalty: self.frequency_penalty,
            logit_bias: self.logit_bias,
            logprobs: self.logprobs,
            top_logprobs: self.top_logprobs,
            max_tokens: self.max_tokens,
            max_completion_tokens: self.max_completion_tokens,
            n: self.n,
            presence_penalty: self.presence_penalty,
            response_format: self.response_format,
            seed: self.seed,
            stop: self.stop,
            stream: self.stream,
            stream_options: self.stream_options,
            thinking: self.thinking,
            temperature: self.temperature,
            top_p: self.top_p,
            tools: self.tools,
            tool_choice: self.tool_choice,
            parallel_tool_calls: self.parallel_tool_calls,
            user: self.user,
            function_call: self.function_call,
            functions: self.functions,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputCreateChatCompletionRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCreateChatCompletionRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCreateChatCompletionRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateChatCompletionRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCreateChatCompletionRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateChatCompletionRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003331`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateChatCompletionRequestFunctionCall {
    Variant1(GatewayInferenceInputCreateChatCompletionRequestFunctionCallVariant1),
    Variant2(GatewayInferenceInputChatCompletionFunctionCallOption),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputCreateChatCompletionRequestFunctionCall {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateChatCompletionRequestFunctionCall([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003332`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateChatCompletionRequestFunctionCallVariant1 {
    None,
    Auto,
    Unknown(String),
}
impl GatewayInferenceInputCreateChatCompletionRequestFunctionCallVariant1 {
    pub fn as_str(&self) -> &str {
        match self {
            Self::None => "none",
            Self::Auto => "auto",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputCreateChatCompletionRequestFunctionCallVariant1 {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de>
    for GatewayInferenceInputCreateChatCompletionRequestFunctionCallVariant1
{
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "none" => Self::None,
            "auto" => Self::Auto,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputCreateChatCompletionRequestFunctionCallVariant1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceInputCreateChatCompletionRequestFunctionCallVariant1([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s003273`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceInputCreateChatCompletionRequestLogitBias(
    Intersection<GatewayInferenceInputCreateChatCompletionRequestLogitBiasLeft, GatewayJsonObject>,
);
impl GatewayInferenceInputCreateChatCompletionRequestLogitBias {
    pub fn new(
        left: GatewayInferenceInputCreateChatCompletionRequestLogitBiasLeft,
        right: GatewayJsonObject,
    ) -> crate::Result<Self> {
        Intersection::new(left, right).map(Self)
    }
    pub fn left(&self) -> &GatewayInferenceInputCreateChatCompletionRequestLogitBiasLeft {
        self.0.left()
    }
    pub fn right(&self) -> &GatewayJsonObject {
        self.0.right()
    }
}
impl fmt::Debug for GatewayInferenceInputCreateChatCompletionRequestLogitBias {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateChatCompletionRequestLogitBias([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003274`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCreateChatCompletionRequestLogitBiasLeft {
    #[serde(flatten)]
    pub extensions: Extensions<OpenValue<FiniteNumber>>,
}
impl Serialize for GatewayInferenceInputCreateChatCompletionRequestLogitBiasLeft {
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
impl GatewayInferenceInputCreateChatCompletionRequestLogitBiasLeft {
    pub fn builder() -> GatewayInferenceInputCreateChatCompletionRequestLogitBiasLeftBuilder {
        GatewayInferenceInputCreateChatCompletionRequestLogitBiasLeftBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003274";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCreateChatCompletionRequestLogitBiasLeftBuilder {
    extensions: Extensions<OpenValue<FiniteNumber>>,
}
impl GatewayInferenceInputCreateChatCompletionRequestLogitBiasLeftBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: OpenValue<FiniteNumber>) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceInputCreateChatCompletionRequestLogitBiasLeft> {
        Ok(
            GatewayInferenceInputCreateChatCompletionRequestLogitBiasLeft {
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputCreateChatCompletionRequestLogitBiasLeft> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCreateChatCompletionRequestLogitBiasLeft::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCreateChatCompletionRequestLogitBiasLeftBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceInputCreateChatCompletionRequestLogitBiasLeftBuilder([REDACTED])",
        )
    }
}
impl fmt::Debug for GatewayInferenceInputCreateChatCompletionRequestLogitBiasLeft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateChatCompletionRequestLogitBiasLeft([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003235`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateChatCompletionRequestModel {
    Variant1(String),
    Variant2(GatewayInferenceInputCreateChatCompletionRequestModelVariant2),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputCreateChatCompletionRequestModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateChatCompletionRequestModel([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003237`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateChatCompletionRequestModelVariant2 {
    Gpt5,
    Gpt5Mini,
    Gpt5Nano,
    O4Mini,
    O3,
    O3Mini,
    O1,
    O1Mini,
    Gpt4o,
    Gpt4oMini,
    Gpt4o20240513,
    Gpt4Turbo,
    Gpt4Turbo20240409,
    Gpt40125Preview,
    Gpt4TurboPreview,
    Gpt41106Preview,
    Gpt4VisionPreview,
    Gpt4,
    Gpt40314,
    Gpt40613,
    Gpt432k,
    Gpt432k0314,
    Gpt432k0613,
    Gpt35Turbo,
    Gpt35Turbo16k,
    Gpt35Turbo0301,
    Gpt35Turbo0613,
    Gpt35Turbo1106,
    Gpt35Turbo0125,
    Gpt35Turbo16k0613,
    Unknown(String),
}
impl GatewayInferenceInputCreateChatCompletionRequestModelVariant2 {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Gpt5 => "gpt-5",
            Self::Gpt5Mini => "gpt-5-mini",
            Self::Gpt5Nano => "gpt-5-nano",
            Self::O4Mini => "o4-mini",
            Self::O3 => "o3",
            Self::O3Mini => "o3-mini",
            Self::O1 => "o1",
            Self::O1Mini => "o1-mini",
            Self::Gpt4o => "gpt-4o",
            Self::Gpt4oMini => "gpt-4o-mini",
            Self::Gpt4o20240513 => "gpt-4o-2024-05-13",
            Self::Gpt4Turbo => "gpt-4-turbo",
            Self::Gpt4Turbo20240409 => "gpt-4-turbo-2024-04-09",
            Self::Gpt40125Preview => "gpt-4-0125-preview",
            Self::Gpt4TurboPreview => "gpt-4-turbo-preview",
            Self::Gpt41106Preview => "gpt-4-1106-preview",
            Self::Gpt4VisionPreview => "gpt-4-vision-preview",
            Self::Gpt4 => "gpt-4",
            Self::Gpt40314 => "gpt-4-0314",
            Self::Gpt40613 => "gpt-4-0613",
            Self::Gpt432k => "gpt-4-32k",
            Self::Gpt432k0314 => "gpt-4-32k-0314",
            Self::Gpt432k0613 => "gpt-4-32k-0613",
            Self::Gpt35Turbo => "gpt-3.5-turbo",
            Self::Gpt35Turbo16k => "gpt-3.5-turbo-16k",
            Self::Gpt35Turbo0301 => "gpt-3.5-turbo-0301",
            Self::Gpt35Turbo0613 => "gpt-3.5-turbo-0613",
            Self::Gpt35Turbo1106 => "gpt-3.5-turbo-1106",
            Self::Gpt35Turbo0125 => "gpt-3.5-turbo-0125",
            Self::Gpt35Turbo16k0613 => "gpt-3.5-turbo-16k-0613",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputCreateChatCompletionRequestModelVariant2 {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputCreateChatCompletionRequestModelVariant2 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "gpt-5" => Self::Gpt5,
            "gpt-5-mini" => Self::Gpt5Mini,
            "gpt-5-nano" => Self::Gpt5Nano,
            "o4-mini" => Self::O4Mini,
            "o3" => Self::O3,
            "o3-mini" => Self::O3Mini,
            "o1" => Self::O1,
            "o1-mini" => Self::O1Mini,
            "gpt-4o" => Self::Gpt4o,
            "gpt-4o-mini" => Self::Gpt4oMini,
            "gpt-4o-2024-05-13" => Self::Gpt4o20240513,
            "gpt-4-turbo" => Self::Gpt4Turbo,
            "gpt-4-turbo-2024-04-09" => Self::Gpt4Turbo20240409,
            "gpt-4-0125-preview" => Self::Gpt40125Preview,
            "gpt-4-turbo-preview" => Self::Gpt4TurboPreview,
            "gpt-4-1106-preview" => Self::Gpt41106Preview,
            "gpt-4-vision-preview" => Self::Gpt4VisionPreview,
            "gpt-4" => Self::Gpt4,
            "gpt-4-0314" => Self::Gpt40314,
            "gpt-4-0613" => Self::Gpt40613,
            "gpt-4-32k" => Self::Gpt432k,
            "gpt-4-32k-0314" => Self::Gpt432k0314,
            "gpt-4-32k-0613" => Self::Gpt432k0613,
            "gpt-3.5-turbo" => Self::Gpt35Turbo,
            "gpt-3.5-turbo-16k" => Self::Gpt35Turbo16k,
            "gpt-3.5-turbo-0301" => Self::Gpt35Turbo0301,
            "gpt-3.5-turbo-0613" => Self::Gpt35Turbo0613,
            "gpt-3.5-turbo-1106" => Self::Gpt35Turbo1106,
            "gpt-3.5-turbo-0125" => Self::Gpt35Turbo0125,
            "gpt-3.5-turbo-16k-0613" => Self::Gpt35Turbo16k0613,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputCreateChatCompletionRequestModelVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateChatCompletionRequestModelVariant2([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003295`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateChatCompletionRequestResponseFormat {
    Variant1(GatewayInferenceInputResponseFormatText),
    Variant2(GatewayInferenceInputResponseFormatJsonSchema),
    Variant3(GatewayInferenceInputResponseFormatJsonObject),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputCreateChatCompletionRequestResponseFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateChatCompletionRequestResponseFormat([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003300`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateChatCompletionRequestStop {
    Variant1(Nullable<String>),
    Variant2(Vec<String>),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputCreateChatCompletionRequestStop {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateChatCompletionRequestStop([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003311`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCreateChatCompletionRequestThinking {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputCreateChatCompletionRequestThinkingType,
    #[serde(rename = "budget_tokens", default)]
    pub budget_tokens: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputCreateChatCompletionRequestThinking {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "budget_tokens"];
        if self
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
        if !self.budget_tokens.is_unset() {
            map.serialize_entry("budget_tokens", &self.budget_tokens)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputCreateChatCompletionRequestThinking {
    pub fn builder() -> GatewayInferenceInputCreateChatCompletionRequestThinkingBuilder {
        GatewayInferenceInputCreateChatCompletionRequestThinkingBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003311";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCreateChatCompletionRequestThinkingBuilder {
    r#type: Option<GatewayInferenceInputCreateChatCompletionRequestThinkingType>,
    budget_tokens: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputCreateChatCompletionRequestThinkingBuilder {
    pub fn r#type(
        mut self,
        value: GatewayInferenceInputCreateChatCompletionRequestThinkingType,
    ) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn budget_tokens(mut self, value: Optional<FiniteNumber>) -> Self {
        self.budget_tokens = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputCreateChatCompletionRequestThinking> {
        Ok(GatewayInferenceInputCreateChatCompletionRequestThinking {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            budget_tokens: self.budget_tokens,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputCreateChatCompletionRequestThinking> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCreateChatCompletionRequestThinking::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCreateChatCompletionRequestThinkingBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateChatCompletionRequestThinkingBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCreateChatCompletionRequestThinking {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateChatCompletionRequestThinking([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003313`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateChatCompletionRequestThinkingType {
    Enabled,
    Disabled,
    Unknown(String),
}
impl GatewayInferenceInputCreateChatCompletionRequestThinkingType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Enabled => "enabled",
            Self::Disabled => "disabled",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputCreateChatCompletionRequestThinkingType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputCreateChatCompletionRequestThinkingType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "enabled" => Self::Enabled,
            "disabled" => Self::Disabled,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputCreateChatCompletionRequestThinkingType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateChatCompletionRequestThinkingType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002088`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCreateCompletionRequest {
    #[serde(rename = "model")]
    pub model: GatewayInferenceInputCreateCompletionRequestModel,
    #[serde(rename = "prompt")]
    pub prompt: Nullable<GatewayInferenceInputCreateCompletionRequestPrompt>,
    #[serde(rename = "best_of", default)]
    pub best_of: Patch<FiniteNumber>,
    #[serde(rename = "echo", default)]
    pub echo: Patch<bool>,
    #[serde(rename = "frequency_penalty", default)]
    pub frequency_penalty: Patch<FiniteNumber>,
    #[serde(rename = "logit_bias", default)]
    pub logit_bias: Patch<GatewayInferenceInputCreateCompletionRequestLogitBias>,
    #[serde(rename = "logprobs", default)]
    pub logprobs: Patch<FiniteNumber>,
    #[serde(rename = "max_tokens", default)]
    pub max_tokens: Patch<FiniteNumber>,
    #[serde(rename = "n", default)]
    pub n: Patch<FiniteNumber>,
    #[serde(rename = "presence_penalty", default)]
    pub presence_penalty: Patch<FiniteNumber>,
    #[serde(rename = "seed", default)]
    pub seed: Patch<FiniteNumber>,
    #[serde(rename = "stop", default)]
    pub stop: Patch<GatewayInferenceInputCreateCompletionRequestStop>,
    #[serde(rename = "stream", default)]
    pub stream: Patch<bool>,
    #[serde(rename = "stream_options", default)]
    pub stream_options: Patch<GatewayInferenceInputChatCompletionStreamOptions>,
    #[serde(rename = "suffix", default)]
    pub suffix: Patch<String>,
    #[serde(rename = "temperature", default)]
    pub temperature: Patch<FiniteNumber>,
    #[serde(rename = "top_p", default)]
    pub top_p: Patch<FiniteNumber>,
    #[serde(rename = "user", default)]
    pub user: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputCreateCompletionRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "model",
            "prompt",
            "best_of",
            "echo",
            "frequency_penalty",
            "logit_bias",
            "logprobs",
            "max_tokens",
            "n",
            "presence_penalty",
            "seed",
            "stop",
            "stream",
            "stream_options",
            "suffix",
            "temperature",
            "top_p",
            "user",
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
        map.serialize_entry("model", &self.model)?;
        map.serialize_entry("prompt", &self.prompt)?;
        if !self.best_of.is_unset() {
            map.serialize_entry("best_of", &self.best_of)?;
        }
        if !self.echo.is_unset() {
            map.serialize_entry("echo", &self.echo)?;
        }
        if !self.frequency_penalty.is_unset() {
            map.serialize_entry("frequency_penalty", &self.frequency_penalty)?;
        }
        if !self.logit_bias.is_unset() {
            map.serialize_entry("logit_bias", &self.logit_bias)?;
        }
        if !self.logprobs.is_unset() {
            map.serialize_entry("logprobs", &self.logprobs)?;
        }
        if !self.max_tokens.is_unset() {
            map.serialize_entry("max_tokens", &self.max_tokens)?;
        }
        if !self.n.is_unset() {
            map.serialize_entry("n", &self.n)?;
        }
        if !self.presence_penalty.is_unset() {
            map.serialize_entry("presence_penalty", &self.presence_penalty)?;
        }
        if !self.seed.is_unset() {
            map.serialize_entry("seed", &self.seed)?;
        }
        if !self.stop.is_unset() {
            map.serialize_entry("stop", &self.stop)?;
        }
        if !self.stream.is_unset() {
            map.serialize_entry("stream", &self.stream)?;
        }
        if !self.stream_options.is_unset() {
            map.serialize_entry("stream_options", &self.stream_options)?;
        }
        if !self.suffix.is_unset() {
            map.serialize_entry("suffix", &self.suffix)?;
        }
        if !self.temperature.is_unset() {
            map.serialize_entry("temperature", &self.temperature)?;
        }
        if !self.top_p.is_unset() {
            map.serialize_entry("top_p", &self.top_p)?;
        }
        if !self.user.is_unset() {
            map.serialize_entry("user", &self.user)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputCreateCompletionRequest {
    pub fn builder() -> GatewayInferenceInputCreateCompletionRequestBuilder {
        GatewayInferenceInputCreateCompletionRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002088";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCreateCompletionRequestBuilder {
    model: Option<GatewayInferenceInputCreateCompletionRequestModel>,
    prompt: Option<Nullable<GatewayInferenceInputCreateCompletionRequestPrompt>>,
    best_of: Patch<FiniteNumber>,
    echo: Patch<bool>,
    frequency_penalty: Patch<FiniteNumber>,
    logit_bias: Patch<GatewayInferenceInputCreateCompletionRequestLogitBias>,
    logprobs: Patch<FiniteNumber>,
    max_tokens: Patch<FiniteNumber>,
    n: Patch<FiniteNumber>,
    presence_penalty: Patch<FiniteNumber>,
    seed: Patch<FiniteNumber>,
    stop: Patch<GatewayInferenceInputCreateCompletionRequestStop>,
    stream: Patch<bool>,
    stream_options: Patch<GatewayInferenceInputChatCompletionStreamOptions>,
    suffix: Patch<String>,
    temperature: Patch<FiniteNumber>,
    top_p: Patch<FiniteNumber>,
    user: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputCreateCompletionRequestBuilder {
    pub fn model(mut self, value: GatewayInferenceInputCreateCompletionRequestModel) -> Self {
        self.model = Some(value);
        self
    }
    pub fn prompt(
        mut self,
        value: Nullable<GatewayInferenceInputCreateCompletionRequestPrompt>,
    ) -> Self {
        self.prompt = Some(value);
        self
    }
    pub fn best_of(mut self, value: Patch<FiniteNumber>) -> Self {
        self.best_of = value;
        self
    }
    pub fn echo(mut self, value: Patch<bool>) -> Self {
        self.echo = value;
        self
    }
    pub fn frequency_penalty(mut self, value: Patch<FiniteNumber>) -> Self {
        self.frequency_penalty = value;
        self
    }
    pub fn logit_bias(
        mut self,
        value: Patch<GatewayInferenceInputCreateCompletionRequestLogitBias>,
    ) -> Self {
        self.logit_bias = value;
        self
    }
    pub fn logprobs(mut self, value: Patch<FiniteNumber>) -> Self {
        self.logprobs = value;
        self
    }
    pub fn max_tokens(mut self, value: Patch<FiniteNumber>) -> Self {
        self.max_tokens = value;
        self
    }
    pub fn n(mut self, value: Patch<FiniteNumber>) -> Self {
        self.n = value;
        self
    }
    pub fn presence_penalty(mut self, value: Patch<FiniteNumber>) -> Self {
        self.presence_penalty = value;
        self
    }
    pub fn seed(mut self, value: Patch<FiniteNumber>) -> Self {
        self.seed = value;
        self
    }
    pub fn stop(mut self, value: Patch<GatewayInferenceInputCreateCompletionRequestStop>) -> Self {
        self.stop = value;
        self
    }
    pub fn stream(mut self, value: Patch<bool>) -> Self {
        self.stream = value;
        self
    }
    pub fn stream_options(
        mut self,
        value: Patch<GatewayInferenceInputChatCompletionStreamOptions>,
    ) -> Self {
        self.stream_options = value;
        self
    }
    pub fn suffix(mut self, value: Patch<String>) -> Self {
        self.suffix = value;
        self
    }
    pub fn temperature(mut self, value: Patch<FiniteNumber>) -> Self {
        self.temperature = value;
        self
    }
    pub fn top_p(mut self, value: Patch<FiniteNumber>) -> Self {
        self.top_p = value;
        self
    }
    pub fn user(mut self, value: Optional<String>) -> Self {
        self.user = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputCreateCompletionRequest> {
        Ok(GatewayInferenceInputCreateCompletionRequest {
            model: self
                .model
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            prompt: self
                .prompt
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            best_of: self.best_of,
            echo: self.echo,
            frequency_penalty: self.frequency_penalty,
            logit_bias: self.logit_bias,
            logprobs: self.logprobs,
            max_tokens: self.max_tokens,
            n: self.n,
            presence_penalty: self.presence_penalty,
            seed: self.seed,
            stop: self.stop,
            stream: self.stream,
            stream_options: self.stream_options,
            suffix: self.suffix,
            temperature: self.temperature,
            top_p: self.top_p,
            user: self.user,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputCreateCompletionRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCreateCompletionRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCreateCompletionRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateCompletionRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCreateCompletionRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateCompletionRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002118`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceInputCreateCompletionRequestLogitBias(
    Intersection<GatewayInferenceInputCreateCompletionRequestLogitBiasLeft, GatewayJsonObject>,
);
impl GatewayInferenceInputCreateCompletionRequestLogitBias {
    pub fn new(
        left: GatewayInferenceInputCreateCompletionRequestLogitBiasLeft,
        right: GatewayJsonObject,
    ) -> crate::Result<Self> {
        Intersection::new(left, right).map(Self)
    }
    pub fn left(&self) -> &GatewayInferenceInputCreateCompletionRequestLogitBiasLeft {
        self.0.left()
    }
    pub fn right(&self) -> &GatewayJsonObject {
        self.0.right()
    }
}
impl fmt::Debug for GatewayInferenceInputCreateCompletionRequestLogitBias {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateCompletionRequestLogitBias([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002119`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCreateCompletionRequestLogitBiasLeft {
    #[serde(flatten)]
    pub extensions: Extensions<OpenValue<FiniteNumber>>,
}
impl Serialize for GatewayInferenceInputCreateCompletionRequestLogitBiasLeft {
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
impl GatewayInferenceInputCreateCompletionRequestLogitBiasLeft {
    pub fn builder() -> GatewayInferenceInputCreateCompletionRequestLogitBiasLeftBuilder {
        GatewayInferenceInputCreateCompletionRequestLogitBiasLeftBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002119";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCreateCompletionRequestLogitBiasLeftBuilder {
    extensions: Extensions<OpenValue<FiniteNumber>>,
}
impl GatewayInferenceInputCreateCompletionRequestLogitBiasLeftBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: OpenValue<FiniteNumber>) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputCreateCompletionRequestLogitBiasLeft> {
        Ok(GatewayInferenceInputCreateCompletionRequestLogitBiasLeft {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputCreateCompletionRequestLogitBiasLeft> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCreateCompletionRequestLogitBiasLeft::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCreateCompletionRequestLogitBiasLeftBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateCompletionRequestLogitBiasLeftBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCreateCompletionRequestLogitBiasLeft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateCompletionRequestLogitBiasLeft([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002091`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateCompletionRequestModel {
    Variant1(String),
    Variant2(GatewayInferenceInputCreateCompletionRequestModelVariant2),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputCreateCompletionRequestModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateCompletionRequestModel([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002093`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateCompletionRequestModelVariant2 {
    Gpt35TurboInstruct,
    Davinci002,
    Babbage002,
    Unknown(String),
}
impl GatewayInferenceInputCreateCompletionRequestModelVariant2 {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Gpt35TurboInstruct => "gpt-3.5-turbo-instruct",
            Self::Davinci002 => "davinci-002",
            Self::Babbage002 => "babbage-002",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputCreateCompletionRequestModelVariant2 {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputCreateCompletionRequestModelVariant2 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "gpt-3.5-turbo-instruct" => Self::Gpt35TurboInstruct,
            "davinci-002" => Self::Davinci002,
            "babbage-002" => Self::Babbage002,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputCreateCompletionRequestModelVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateCompletionRequestModelVariant2([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002098`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateCompletionRequestPrompt {
    Variant1(String),
    Variant2(Vec<String>),
    Variant3(Vec<FiniteNumber>),
    Variant4(Vec<Vec<FiniteNumber>>),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputCreateCompletionRequestPrompt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateCompletionRequestPrompt([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002138`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateCompletionRequestStop {
    Variant1(Nullable<String>),
    Variant2(Vec<String>),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputCreateCompletionRequestStop {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateCompletionRequestStop([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003337`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCreateEmbeddingRequest {
    #[serde(rename = "input")]
    pub input: GatewayInferenceInputCreateEmbeddingRequestInput,
    #[serde(rename = "model")]
    pub model: GatewayInferenceInputCreateEmbeddingRequestModel,
    #[serde(rename = "encoding_format", default)]
    pub encoding_format: Optional<GatewayInferenceInputCreateEmbeddingRequestEncodingFormat>,
    #[serde(rename = "dimensions", default)]
    pub dimensions: Optional<FiniteNumber>,
    #[serde(rename = "user", default)]
    pub user: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputCreateEmbeddingRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["input", "model", "encoding_format", "dimensions", "user"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("input", &self.input)?;
        map.serialize_entry("model", &self.model)?;
        if !self.encoding_format.is_unset() {
            map.serialize_entry("encoding_format", &self.encoding_format)?;
        }
        if !self.dimensions.is_unset() {
            map.serialize_entry("dimensions", &self.dimensions)?;
        }
        if !self.user.is_unset() {
            map.serialize_entry("user", &self.user)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputCreateEmbeddingRequest {
    pub fn builder() -> GatewayInferenceInputCreateEmbeddingRequestBuilder {
        GatewayInferenceInputCreateEmbeddingRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003337";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCreateEmbeddingRequestBuilder {
    input: Option<GatewayInferenceInputCreateEmbeddingRequestInput>,
    model: Option<GatewayInferenceInputCreateEmbeddingRequestModel>,
    encoding_format: Optional<GatewayInferenceInputCreateEmbeddingRequestEncodingFormat>,
    dimensions: Optional<FiniteNumber>,
    user: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputCreateEmbeddingRequestBuilder {
    pub fn input(mut self, value: GatewayInferenceInputCreateEmbeddingRequestInput) -> Self {
        self.input = Some(value);
        self
    }
    pub fn model(mut self, value: GatewayInferenceInputCreateEmbeddingRequestModel) -> Self {
        self.model = Some(value);
        self
    }
    pub fn encoding_format(
        mut self,
        value: Optional<GatewayInferenceInputCreateEmbeddingRequestEncodingFormat>,
    ) -> Self {
        self.encoding_format = value;
        self
    }
    pub fn dimensions(mut self, value: Optional<FiniteNumber>) -> Self {
        self.dimensions = value;
        self
    }
    pub fn user(mut self, value: Optional<String>) -> Self {
        self.user = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputCreateEmbeddingRequest> {
        Ok(GatewayInferenceInputCreateEmbeddingRequest {
            input: self
                .input
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            model: self
                .model
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            encoding_format: self.encoding_format,
            dimensions: self.dimensions,
            user: self.user,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputCreateEmbeddingRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCreateEmbeddingRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCreateEmbeddingRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateEmbeddingRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCreateEmbeddingRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateEmbeddingRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003356`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateEmbeddingRequestEncodingFormat {
    Float,
    Base64,
    Unknown(String),
}
impl GatewayInferenceInputCreateEmbeddingRequestEncodingFormat {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Float => "float",
            Self::Base64 => "base64",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputCreateEmbeddingRequestEncodingFormat {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputCreateEmbeddingRequestEncodingFormat {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "float" => Self::Float,
            "base64" => Self::Base64,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputCreateEmbeddingRequestEncodingFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateEmbeddingRequestEncodingFormat([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003340`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateEmbeddingRequestInput {
    Variant1(String),
    Variant2(Vec<String>),
    Variant3(Vec<FiniteNumber>),
    Variant4(Vec<Vec<FiniteNumber>>),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputCreateEmbeddingRequestInput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateEmbeddingRequestInput([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003349`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateEmbeddingRequestModel {
    Variant1(String),
    Variant2(GatewayInferenceInputCreateEmbeddingRequestModelVariant2),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputCreateEmbeddingRequestModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateEmbeddingRequestModel([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003351`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateEmbeddingRequestModelVariant2 {
    TextEmbeddingAda002,
    TextEmbedding3Small,
    TextEmbedding3Large,
    Unknown(String),
}
impl GatewayInferenceInputCreateEmbeddingRequestModelVariant2 {
    pub fn as_str(&self) -> &str {
        match self {
            Self::TextEmbeddingAda002 => "text-embedding-ada-002",
            Self::TextEmbedding3Small => "text-embedding-3-small",
            Self::TextEmbedding3Large => "text-embedding-3-large",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputCreateEmbeddingRequestModelVariant2 {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputCreateEmbeddingRequestModelVariant2 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "text-embedding-ada-002" => Self::TextEmbeddingAda002,
            "text-embedding-3-small" => Self::TextEmbedding3Small,
            "text-embedding-3-large" => Self::TextEmbedding3Large,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputCreateEmbeddingRequestModelVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateEmbeddingRequestModelVariant2([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004894`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCreateFileRequest {
    #[serde(rename = "file")]
    pub file: BinaryFile,
    #[serde(rename = "purpose")]
    pub purpose: GatewayInferenceInputCreateFileRequestPurpose,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputCreateFileRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["file", "purpose"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("file", &self.file)?;
        map.serialize_entry("purpose", &self.purpose)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputCreateFileRequest {
    pub fn builder() -> GatewayInferenceInputCreateFileRequestBuilder {
        GatewayInferenceInputCreateFileRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004894";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCreateFileRequestBuilder {
    file: Option<BinaryFile>,
    purpose: Option<GatewayInferenceInputCreateFileRequestPurpose>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputCreateFileRequestBuilder {
    pub fn file(mut self, value: BinaryFile) -> Self {
        self.file = Some(value);
        self
    }
    pub fn purpose(mut self, value: GatewayInferenceInputCreateFileRequestPurpose) -> Self {
        self.purpose = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputCreateFileRequest> {
        Ok(GatewayInferenceInputCreateFileRequest {
            file: self
                .file
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            purpose: self
                .purpose
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for GatewayInferenceInputCreateFileRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateFileRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCreateFileRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateFileRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004899`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateFileRequestPurpose {
    Assistants,
    Batch,
    FineTune,
    Vision,
    Unknown(String),
}
impl GatewayInferenceInputCreateFileRequestPurpose {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Assistants => "assistants",
            Self::Batch => "batch",
            Self::FineTune => "fine-tune",
            Self::Vision => "vision",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputCreateFileRequestPurpose {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputCreateFileRequestPurpose {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "assistants" => Self::Assistants,
            "batch" => Self::Batch,
            "fine-tune" => Self::FineTune,
            "vision" => Self::Vision,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputCreateFileRequestPurpose {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateFileRequestPurpose([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004910`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateFineTuningJobRequest {
    Variant1(GatewayInferenceInputOpenAIFinetuneJob),
    Variant2(GatewayInferenceInputBedrockFinetuneJob),
    Variant3(GatewayInferenceInputPortkeyFinetuneJob),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputCreateFineTuningJobRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateFineTuningJobRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004590`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCreateImageEditRequest {
    #[serde(rename = "image")]
    pub image: BinaryFile,
    #[serde(rename = "prompt")]
    pub prompt: String,
    #[serde(rename = "mask", default)]
    pub mask: Optional<BinaryFile>,
    #[serde(rename = "model", default)]
    pub model: Patch<GatewayInferenceInputCreateImageEditRequestModel>,
    #[serde(rename = "n", default)]
    pub n: Patch<FiniteNumber>,
    #[serde(rename = "size", default)]
    pub size: Patch<GatewayInferenceInputCreateImageEditRequestSize>,
    #[serde(rename = "response_format", default)]
    pub response_format: Patch<GatewayInferenceInputCreateImageEditRequestResponseFormat>,
    #[serde(rename = "user", default)]
    pub user: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputCreateImageEditRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "image",
            "prompt",
            "mask",
            "model",
            "n",
            "size",
            "response_format",
            "user",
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
        map.serialize_entry("image", &self.image)?;
        map.serialize_entry("prompt", &self.prompt)?;
        if !self.mask.is_unset() {
            map.serialize_entry("mask", &self.mask)?;
        }
        if !self.model.is_unset() {
            map.serialize_entry("model", &self.model)?;
        }
        if !self.n.is_unset() {
            map.serialize_entry("n", &self.n)?;
        }
        if !self.size.is_unset() {
            map.serialize_entry("size", &self.size)?;
        }
        if !self.response_format.is_unset() {
            map.serialize_entry("response_format", &self.response_format)?;
        }
        if !self.user.is_unset() {
            map.serialize_entry("user", &self.user)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputCreateImageEditRequest {
    pub fn builder() -> GatewayInferenceInputCreateImageEditRequestBuilder {
        GatewayInferenceInputCreateImageEditRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004590";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCreateImageEditRequestBuilder {
    image: Option<BinaryFile>,
    prompt: Option<String>,
    mask: Optional<BinaryFile>,
    model: Patch<GatewayInferenceInputCreateImageEditRequestModel>,
    n: Patch<FiniteNumber>,
    size: Patch<GatewayInferenceInputCreateImageEditRequestSize>,
    response_format: Patch<GatewayInferenceInputCreateImageEditRequestResponseFormat>,
    user: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputCreateImageEditRequestBuilder {
    pub fn image(mut self, value: BinaryFile) -> Self {
        self.image = Some(value);
        self
    }
    pub fn prompt(mut self, value: String) -> Self {
        self.prompt = Some(value);
        self
    }
    pub fn mask(mut self, value: Optional<BinaryFile>) -> Self {
        self.mask = value;
        self
    }
    pub fn model(mut self, value: Patch<GatewayInferenceInputCreateImageEditRequestModel>) -> Self {
        self.model = value;
        self
    }
    pub fn n(mut self, value: Patch<FiniteNumber>) -> Self {
        self.n = value;
        self
    }
    pub fn size(mut self, value: Patch<GatewayInferenceInputCreateImageEditRequestSize>) -> Self {
        self.size = value;
        self
    }
    pub fn response_format(
        mut self,
        value: Patch<GatewayInferenceInputCreateImageEditRequestResponseFormat>,
    ) -> Self {
        self.response_format = value;
        self
    }
    pub fn user(mut self, value: Optional<String>) -> Self {
        self.user = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputCreateImageEditRequest> {
        Ok(GatewayInferenceInputCreateImageEditRequest {
            image: self
                .image
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            prompt: self
                .prompt
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            mask: self.mask,
            model: self.model,
            n: self.n,
            size: self.size,
            response_format: self.response_format,
            user: self.user,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for GatewayInferenceInputCreateImageEditRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateImageEditRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCreateImageEditRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateImageEditRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004601`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateImageEditRequestModel {
    Variant1(String),
    Variant2(GatewayInferenceInputCreateImageEditRequestModelVariant2),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputCreateImageEditRequestModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateImageEditRequestModel([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004603`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateImageEditRequestModelVariant2 {
    DallE2,
}
impl GatewayInferenceInputCreateImageEditRequestModelVariant2 {
    pub fn as_str(&self) -> &str {
        match self {
            Self::DallE2 => "dall-e-2",
        }
    }
}
impl Serialize for GatewayInferenceInputCreateImageEditRequestModelVariant2 {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputCreateImageEditRequestModelVariant2 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "dall-e-2" => Ok(Self::DallE2),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputCreateImageEditRequestModelVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateImageEditRequestModelVariant2([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004615`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateImageEditRequestResponseFormat {
    Url,
    B64Json,
    Unknown(String),
}
impl GatewayInferenceInputCreateImageEditRequestResponseFormat {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Url => "url",
            Self::B64Json => "b64_json",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputCreateImageEditRequestResponseFormat {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputCreateImageEditRequestResponseFormat {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "url" => Self::Url,
            "b64_json" => Self::B64Json,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputCreateImageEditRequestResponseFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateImageEditRequestResponseFormat([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004609`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateImageEditRequestSize {
    Model256x256,
    Model512x512,
    Model1024x1024,
    Unknown(String),
}
impl GatewayInferenceInputCreateImageEditRequestSize {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Model256x256 => "256x256",
            Self::Model512x512 => "512x512",
            Self::Model1024x1024 => "1024x1024",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputCreateImageEditRequestSize {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputCreateImageEditRequestSize {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "256x256" => Self::Model256x256,
            "512x512" => Self::Model512x512,
            "1024x1024" => Self::Model1024x1024,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputCreateImageEditRequestSize {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateImageEditRequestSize([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004538`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCreateImageRequest {
    #[serde(rename = "prompt")]
    pub prompt: String,
    #[serde(rename = "model", default)]
    pub model: Patch<GatewayInferenceInputCreateImageRequestModel>,
    #[serde(rename = "n", default)]
    pub n: Patch<FiniteNumber>,
    #[serde(rename = "quality", default)]
    pub quality: Optional<GatewayInferenceInputCreateImageRequestQuality>,
    #[serde(rename = "response_format", default)]
    pub response_format: Patch<GatewayInferenceInputCreateImageRequestResponseFormat>,
    #[serde(rename = "size", default)]
    pub size: Patch<GatewayInferenceInputCreateImageRequestSize>,
    #[serde(rename = "style", default)]
    pub style: Patch<GatewayInferenceInputCreateImageRequestStyle>,
    #[serde(rename = "user", default)]
    pub user: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputCreateImageRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "prompt",
            "model",
            "n",
            "quality",
            "response_format",
            "size",
            "style",
            "user",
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
        map.serialize_entry("prompt", &self.prompt)?;
        if !self.model.is_unset() {
            map.serialize_entry("model", &self.model)?;
        }
        if !self.n.is_unset() {
            map.serialize_entry("n", &self.n)?;
        }
        if !self.quality.is_unset() {
            map.serialize_entry("quality", &self.quality)?;
        }
        if !self.response_format.is_unset() {
            map.serialize_entry("response_format", &self.response_format)?;
        }
        if !self.size.is_unset() {
            map.serialize_entry("size", &self.size)?;
        }
        if !self.style.is_unset() {
            map.serialize_entry("style", &self.style)?;
        }
        if !self.user.is_unset() {
            map.serialize_entry("user", &self.user)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputCreateImageRequest {
    pub fn builder() -> GatewayInferenceInputCreateImageRequestBuilder {
        GatewayInferenceInputCreateImageRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004538";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCreateImageRequestBuilder {
    prompt: Option<String>,
    model: Patch<GatewayInferenceInputCreateImageRequestModel>,
    n: Patch<FiniteNumber>,
    quality: Optional<GatewayInferenceInputCreateImageRequestQuality>,
    response_format: Patch<GatewayInferenceInputCreateImageRequestResponseFormat>,
    size: Patch<GatewayInferenceInputCreateImageRequestSize>,
    style: Patch<GatewayInferenceInputCreateImageRequestStyle>,
    user: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputCreateImageRequestBuilder {
    pub fn prompt(mut self, value: String) -> Self {
        self.prompt = Some(value);
        self
    }
    pub fn model(mut self, value: Patch<GatewayInferenceInputCreateImageRequestModel>) -> Self {
        self.model = value;
        self
    }
    pub fn n(mut self, value: Patch<FiniteNumber>) -> Self {
        self.n = value;
        self
    }
    pub fn quality(
        mut self,
        value: Optional<GatewayInferenceInputCreateImageRequestQuality>,
    ) -> Self {
        self.quality = value;
        self
    }
    pub fn response_format(
        mut self,
        value: Patch<GatewayInferenceInputCreateImageRequestResponseFormat>,
    ) -> Self {
        self.response_format = value;
        self
    }
    pub fn size(mut self, value: Patch<GatewayInferenceInputCreateImageRequestSize>) -> Self {
        self.size = value;
        self
    }
    pub fn style(mut self, value: Patch<GatewayInferenceInputCreateImageRequestStyle>) -> Self {
        self.style = value;
        self
    }
    pub fn user(mut self, value: Optional<String>) -> Self {
        self.user = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputCreateImageRequest> {
        Ok(GatewayInferenceInputCreateImageRequest {
            prompt: self
                .prompt
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            model: self.model,
            n: self.n,
            quality: self.quality,
            response_format: self.response_format,
            size: self.size,
            style: self.style,
            user: self.user,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputCreateImageRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCreateImageRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCreateImageRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateImageRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCreateImageRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateImageRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004544`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateImageRequestModel {
    Variant1(String),
    Variant2(GatewayInferenceInputCreateImageRequestModelVariant2),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputCreateImageRequestModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateImageRequestModel([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004546`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateImageRequestModelVariant2 {
    DallE2,
    DallE3,
    Unknown(String),
}
impl GatewayInferenceInputCreateImageRequestModelVariant2 {
    pub fn as_str(&self) -> &str {
        match self {
            Self::DallE2 => "dall-e-2",
            Self::DallE3 => "dall-e-3",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputCreateImageRequestModelVariant2 {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputCreateImageRequestModelVariant2 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "dall-e-2" => Self::DallE2,
            "dall-e-3" => Self::DallE3,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputCreateImageRequestModelVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateImageRequestModelVariant2([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004553`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateImageRequestQuality {
    Standard,
    Hd,
    Unknown(String),
}
impl GatewayInferenceInputCreateImageRequestQuality {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Standard => "standard",
            Self::Hd => "hd",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputCreateImageRequestQuality {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputCreateImageRequestQuality {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "standard" => Self::Standard,
            "hd" => Self::Hd,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputCreateImageRequestQuality {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateImageRequestQuality([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004558`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateImageRequestResponseFormat {
    Url,
    B64Json,
    Unknown(String),
}
impl GatewayInferenceInputCreateImageRequestResponseFormat {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Url => "url",
            Self::B64Json => "b64_json",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputCreateImageRequestResponseFormat {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputCreateImageRequestResponseFormat {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "url" => Self::Url,
            "b64_json" => Self::B64Json,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputCreateImageRequestResponseFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateImageRequestResponseFormat([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004563`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateImageRequestSize {
    Model256x256,
    Model512x512,
    Model1024x1024,
    Model1792x1024,
    Model1024x1792,
    Unknown(String),
}
impl GatewayInferenceInputCreateImageRequestSize {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Model256x256 => "256x256",
            Self::Model512x512 => "512x512",
            Self::Model1024x1024 => "1024x1024",
            Self::Model1792x1024 => "1792x1024",
            Self::Model1024x1792 => "1024x1792",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputCreateImageRequestSize {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputCreateImageRequestSize {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "256x256" => Self::Model256x256,
            "512x512" => Self::Model512x512,
            "1024x1024" => Self::Model1024x1024,
            "1792x1024" => Self::Model1792x1024,
            "1024x1792" => Self::Model1024x1792,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputCreateImageRequestSize {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateImageRequestSize([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004571`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateImageRequestStyle {
    Vivid,
    Natural,
    Unknown(String),
}
impl GatewayInferenceInputCreateImageRequestStyle {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Vivid => "vivid",
            Self::Natural => "natural",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputCreateImageRequestStyle {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputCreateImageRequestStyle {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "vivid" => Self::Vivid,
            "natural" => Self::Natural,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputCreateImageRequestStyle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateImageRequestStyle([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004620`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCreateImageVariationRequest {
    #[serde(rename = "image")]
    pub image: BinaryFile,
    #[serde(rename = "model", default)]
    pub model: Patch<GatewayInferenceInputCreateImageVariationRequestModel>,
    #[serde(rename = "n", default)]
    pub n: Patch<FiniteNumber>,
    #[serde(rename = "response_format", default)]
    pub response_format: Patch<GatewayInferenceInputCreateImageVariationRequestResponseFormat>,
    #[serde(rename = "size", default)]
    pub size: Patch<GatewayInferenceInputCreateImageVariationRequestSize>,
    #[serde(rename = "user", default)]
    pub user: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputCreateImageVariationRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["image", "model", "n", "response_format", "size", "user"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("image", &self.image)?;
        if !self.model.is_unset() {
            map.serialize_entry("model", &self.model)?;
        }
        if !self.n.is_unset() {
            map.serialize_entry("n", &self.n)?;
        }
        if !self.response_format.is_unset() {
            map.serialize_entry("response_format", &self.response_format)?;
        }
        if !self.size.is_unset() {
            map.serialize_entry("size", &self.size)?;
        }
        if !self.user.is_unset() {
            map.serialize_entry("user", &self.user)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputCreateImageVariationRequest {
    pub fn builder() -> GatewayInferenceInputCreateImageVariationRequestBuilder {
        GatewayInferenceInputCreateImageVariationRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004620";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCreateImageVariationRequestBuilder {
    image: Option<BinaryFile>,
    model: Patch<GatewayInferenceInputCreateImageVariationRequestModel>,
    n: Patch<FiniteNumber>,
    response_format: Patch<GatewayInferenceInputCreateImageVariationRequestResponseFormat>,
    size: Patch<GatewayInferenceInputCreateImageVariationRequestSize>,
    user: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputCreateImageVariationRequestBuilder {
    pub fn image(mut self, value: BinaryFile) -> Self {
        self.image = Some(value);
        self
    }
    pub fn model(
        mut self,
        value: Patch<GatewayInferenceInputCreateImageVariationRequestModel>,
    ) -> Self {
        self.model = value;
        self
    }
    pub fn n(mut self, value: Patch<FiniteNumber>) -> Self {
        self.n = value;
        self
    }
    pub fn response_format(
        mut self,
        value: Patch<GatewayInferenceInputCreateImageVariationRequestResponseFormat>,
    ) -> Self {
        self.response_format = value;
        self
    }
    pub fn size(
        mut self,
        value: Patch<GatewayInferenceInputCreateImageVariationRequestSize>,
    ) -> Self {
        self.size = value;
        self
    }
    pub fn user(mut self, value: Optional<String>) -> Self {
        self.user = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputCreateImageVariationRequest> {
        Ok(GatewayInferenceInputCreateImageVariationRequest {
            image: self
                .image
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            model: self.model,
            n: self.n,
            response_format: self.response_format,
            size: self.size,
            user: self.user,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for GatewayInferenceInputCreateImageVariationRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateImageVariationRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCreateImageVariationRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateImageVariationRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004627`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateImageVariationRequestModel {
    Variant1(String),
    Variant2(GatewayInferenceInputCreateImageVariationRequestModelVariant2),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputCreateImageVariationRequestModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateImageVariationRequestModel([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004629`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateImageVariationRequestModelVariant2 {
    DallE2,
}
impl GatewayInferenceInputCreateImageVariationRequestModelVariant2 {
    pub fn as_str(&self) -> &str {
        match self {
            Self::DallE2 => "dall-e-2",
        }
    }
}
impl Serialize for GatewayInferenceInputCreateImageVariationRequestModelVariant2 {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputCreateImageVariationRequestModelVariant2 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "dall-e-2" => Ok(Self::DallE2),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputCreateImageVariationRequestModelVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateImageVariationRequestModelVariant2([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004635`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateImageVariationRequestResponseFormat {
    Url,
    B64Json,
    Unknown(String),
}
impl GatewayInferenceInputCreateImageVariationRequestResponseFormat {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Url => "url",
            Self::B64Json => "b64_json",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputCreateImageVariationRequestResponseFormat {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputCreateImageVariationRequestResponseFormat {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "url" => Self::Url,
            "b64_json" => Self::B64Json,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputCreateImageVariationRequestResponseFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateImageVariationRequestResponseFormat([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004640`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateImageVariationRequestSize {
    Model256x256,
    Model512x512,
    Model1024x1024,
    Unknown(String),
}
impl GatewayInferenceInputCreateImageVariationRequestSize {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Model256x256 => "256x256",
            Self::Model512x512 => "512x512",
            Self::Model1024x1024 => "1024x1024",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputCreateImageVariationRequestSize {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputCreateImageVariationRequestSize {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "256x256" => Self::Model256x256,
            "512x512" => Self::Model512x512,
            "1024x1024" => Self::Model1024x1024,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputCreateImageVariationRequestSize {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateImageVariationRequestSize([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005843`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateLogsRequest {
    Variant1(GatewayInferenceInputCustomLog),
    Variant2(Vec<GatewayInferenceInputCustomLog>),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputCreateLogsRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateLogsRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005207`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCreateModerationRequest {
    #[serde(rename = "input")]
    pub input: GatewayInferenceInputCreateModerationRequestInput,
    #[serde(rename = "model", default)]
    pub model: Optional<GatewayInferenceInputCreateModerationRequestModel>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputCreateModerationRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["input", "model"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("input", &self.input)?;
        if !self.model.is_unset() {
            map.serialize_entry("model", &self.model)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputCreateModerationRequest {
    pub fn builder() -> GatewayInferenceInputCreateModerationRequestBuilder {
        GatewayInferenceInputCreateModerationRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005207";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCreateModerationRequestBuilder {
    input: Option<GatewayInferenceInputCreateModerationRequestInput>,
    model: Optional<GatewayInferenceInputCreateModerationRequestModel>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputCreateModerationRequestBuilder {
    pub fn input(mut self, value: GatewayInferenceInputCreateModerationRequestInput) -> Self {
        self.input = Some(value);
        self
    }
    pub fn model(
        mut self,
        value: Optional<GatewayInferenceInputCreateModerationRequestModel>,
    ) -> Self {
        self.model = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputCreateModerationRequest> {
        Ok(GatewayInferenceInputCreateModerationRequest {
            input: self
                .input
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            model: self.model,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputCreateModerationRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCreateModerationRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCreateModerationRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateModerationRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCreateModerationRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateModerationRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005210`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateModerationRequestInput {
    Variant1(String),
    Variant2(Vec<String>),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputCreateModerationRequestInput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateModerationRequestInput([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005215`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateModerationRequestModel {
    Variant1(String),
    Variant2(GatewayInferenceInputCreateModerationRequestModelVariant2),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputCreateModerationRequestModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateModerationRequestModel([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005217`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateModerationRequestModelVariant2 {
    TextModerationLatest,
    TextModerationStable,
    Unknown(String),
}
impl GatewayInferenceInputCreateModerationRequestModelVariant2 {
    pub fn as_str(&self) -> &str {
        match self {
            Self::TextModerationLatest => "text-moderation-latest",
            Self::TextModerationStable => "text-moderation-stable",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputCreateModerationRequestModelVariant2 {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputCreateModerationRequestModelVariant2 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "text-moderation-latest" => Self::TextModerationLatest,
            "text-moderation-stable" => Self::TextModerationStable,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputCreateModerationRequestModelVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateModerationRequestModelVariant2([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004700`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCreateOcrRequest {
    #[serde(rename = "model")]
    pub model: String,
    #[serde(rename = "document")]
    pub document: GatewayInferenceInputCreateOcrRequestDocument,
    #[serde(rename = "include_image_base64", default)]
    pub include_image_base64: Optional<bool>,
    #[serde(rename = "image_limit", default)]
    pub image_limit: Optional<FiniteNumber>,
    #[serde(rename = "image_min_size", default)]
    pub image_min_size: Optional<FiniteNumber>,
    #[serde(rename = "pages", default)]
    pub pages: Optional<Vec<FiniteNumber>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputCreateOcrRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "model",
            "document",
            "include_image_base64",
            "image_limit",
            "image_min_size",
            "pages",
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
        map.serialize_entry("model", &self.model)?;
        map.serialize_entry("document", &self.document)?;
        if !self.include_image_base64.is_unset() {
            map.serialize_entry("include_image_base64", &self.include_image_base64)?;
        }
        if !self.image_limit.is_unset() {
            map.serialize_entry("image_limit", &self.image_limit)?;
        }
        if !self.image_min_size.is_unset() {
            map.serialize_entry("image_min_size", &self.image_min_size)?;
        }
        if !self.pages.is_unset() {
            map.serialize_entry("pages", &self.pages)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputCreateOcrRequest {
    pub fn builder() -> GatewayInferenceInputCreateOcrRequestBuilder {
        GatewayInferenceInputCreateOcrRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004700";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCreateOcrRequestBuilder {
    model: Option<String>,
    document: Option<GatewayInferenceInputCreateOcrRequestDocument>,
    include_image_base64: Optional<bool>,
    image_limit: Optional<FiniteNumber>,
    image_min_size: Optional<FiniteNumber>,
    pages: Optional<Vec<FiniteNumber>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputCreateOcrRequestBuilder {
    pub fn model(mut self, value: String) -> Self {
        self.model = Some(value);
        self
    }
    pub fn document(mut self, value: GatewayInferenceInputCreateOcrRequestDocument) -> Self {
        self.document = Some(value);
        self
    }
    pub fn include_image_base64(mut self, value: Optional<bool>) -> Self {
        self.include_image_base64 = value;
        self
    }
    pub fn image_limit(mut self, value: Optional<FiniteNumber>) -> Self {
        self.image_limit = value;
        self
    }
    pub fn image_min_size(mut self, value: Optional<FiniteNumber>) -> Self {
        self.image_min_size = value;
        self
    }
    pub fn pages(mut self, value: Optional<Vec<FiniteNumber>>) -> Self {
        self.pages = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputCreateOcrRequest> {
        Ok(GatewayInferenceInputCreateOcrRequest {
            model: self
                .model
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            document: self
                .document
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            include_image_base64: self.include_image_base64,
            image_limit: self.image_limit,
            image_min_size: self.image_min_size,
            pages: self.pages,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputCreateOcrRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCreateOcrRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCreateOcrRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateOcrRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCreateOcrRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateOcrRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004704`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCreateOcrRequestDocument {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputCreateOcrRequestDocumentType,
    #[serde(rename = "document_url", default)]
    pub document_url: Optional<String>,
    #[serde(rename = "image_url", default)]
    pub image_url: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputCreateOcrRequestDocument {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "document_url", "image_url"];
        if self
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
        if !self.document_url.is_unset() {
            map.serialize_entry("document_url", &self.document_url)?;
        }
        if !self.image_url.is_unset() {
            map.serialize_entry("image_url", &self.image_url)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputCreateOcrRequestDocument {
    pub fn builder() -> GatewayInferenceInputCreateOcrRequestDocumentBuilder {
        GatewayInferenceInputCreateOcrRequestDocumentBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004704";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCreateOcrRequestDocumentBuilder {
    r#type: Option<GatewayInferenceInputCreateOcrRequestDocumentType>,
    document_url: Optional<String>,
    image_url: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputCreateOcrRequestDocumentBuilder {
    pub fn r#type(mut self, value: GatewayInferenceInputCreateOcrRequestDocumentType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn document_url(mut self, value: Optional<String>) -> Self {
        self.document_url = value;
        self
    }
    pub fn image_url(mut self, value: Optional<String>) -> Self {
        self.image_url = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputCreateOcrRequestDocument> {
        Ok(GatewayInferenceInputCreateOcrRequestDocument {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            document_url: self.document_url,
            image_url: self.image_url,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputCreateOcrRequestDocument> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCreateOcrRequestDocument::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCreateOcrRequestDocumentBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateOcrRequestDocumentBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCreateOcrRequestDocument {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateOcrRequestDocument([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004706`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateOcrRequestDocumentType {
    DocumentUrl,
    ImageUrl,
    Unknown(String),
}
impl GatewayInferenceInputCreateOcrRequestDocumentType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::DocumentUrl => "document_url",
            Self::ImageUrl => "image_url",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputCreateOcrRequestDocumentType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputCreateOcrRequestDocumentType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "document_url" => Self::DocumentUrl,
            "image_url" => Self::ImageUrl,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputCreateOcrRequestDocumentType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateOcrRequestDocumentType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002224`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreatePromptCompletionRequest {
    Variant1(GatewayInferenceInputCreatePromptCompletionRequestVariant1),
    Variant2(GatewayInferenceInputCreatePromptCompletionRequestVariant2),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputCreatePromptCompletionRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreatePromptCompletionRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002226`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCreatePromptCompletionRequestVariant1 {
    #[serde(rename = "messages", default)]
    pub messages: Optional<Vec<GatewayInferenceInputChatCompletionRequestMessage>>,
    #[serde(rename = "model", default)]
    pub model: Optional<GatewayInferenceInputCreatePromptCompletionRequestVariant1Model>,
    #[serde(rename = "frequency_penalty", default)]
    pub frequency_penalty: Patch<FiniteNumber>,
    #[serde(rename = "logit_bias", default)]
    pub logit_bias: Patch<GatewayInferenceInputCreatePromptCompletionRequestVariant1LogitBias>,
    #[serde(rename = "logprobs", default)]
    pub logprobs: Patch<bool>,
    #[serde(rename = "top_logprobs", default)]
    pub top_logprobs: Patch<FiniteNumber>,
    #[serde(rename = "max_tokens", default)]
    pub max_tokens: Patch<FiniteNumber>,
    #[serde(rename = "max_completion_tokens", default)]
    pub max_completion_tokens: Patch<FiniteNumber>,
    #[serde(rename = "n", default)]
    pub n: Patch<FiniteNumber>,
    #[serde(rename = "presence_penalty", default)]
    pub presence_penalty: Patch<FiniteNumber>,
    #[serde(rename = "response_format", default)]
    pub response_format:
        Optional<GatewayInferenceInputCreatePromptCompletionRequestVariant1ResponseFormat>,
    #[serde(rename = "seed", default)]
    pub seed: Patch<FiniteNumber>,
    #[serde(rename = "stop", default)]
    pub stop: Patch<GatewayInferenceInputCreatePromptCompletionRequestVariant1Stop>,
    #[serde(rename = "stream", default)]
    pub stream: Optional<bool>,
    #[serde(rename = "stream_options", default)]
    pub stream_options: Patch<GatewayInferenceInputChatCompletionStreamOptions>,
    #[serde(rename = "thinking", default)]
    pub thinking: Patch<GatewayInferenceInputCreatePromptCompletionRequestVariant1Thinking>,
    #[serde(rename = "temperature", default)]
    pub temperature: Patch<FiniteNumber>,
    #[serde(rename = "top_p", default)]
    pub top_p: Patch<FiniteNumber>,
    #[serde(rename = "tools", default)]
    pub tools: Optional<Vec<GatewayInferenceInputChatCompletionTool>>,
    #[serde(rename = "tool_choice", default)]
    pub tool_choice: Optional<GatewayInferenceInputChatCompletionToolChoiceOption>,
    #[serde(rename = "parallel_tool_calls", default)]
    pub parallel_tool_calls: Optional<GatewayInferenceInputParallelToolCalls>,
    #[serde(rename = "user", default)]
    pub user: Optional<String>,
    #[serde(rename = "function_call", default)]
    pub function_call:
        Optional<GatewayInferenceInputCreatePromptCompletionRequestVariant1FunctionCall>,
    #[serde(rename = "functions", default)]
    pub functions: Optional<Vec<GatewayInferenceInputChatCompletionFunctions>>,
    #[serde(rename = "variables")]
    pub variables: GatewayInferenceInputCreatePromptCompletionRequestVariant1Variables,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputCreatePromptCompletionRequestVariant1 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "messages",
            "model",
            "frequency_penalty",
            "logit_bias",
            "logprobs",
            "top_logprobs",
            "max_tokens",
            "max_completion_tokens",
            "n",
            "presence_penalty",
            "response_format",
            "seed",
            "stop",
            "stream",
            "stream_options",
            "thinking",
            "temperature",
            "top_p",
            "tools",
            "tool_choice",
            "parallel_tool_calls",
            "user",
            "function_call",
            "functions",
            "variables",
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
        if !self.messages.is_unset() {
            map.serialize_entry("messages", &self.messages)?;
        }
        if !self.model.is_unset() {
            map.serialize_entry("model", &self.model)?;
        }
        if !self.frequency_penalty.is_unset() {
            map.serialize_entry("frequency_penalty", &self.frequency_penalty)?;
        }
        if !self.logit_bias.is_unset() {
            map.serialize_entry("logit_bias", &self.logit_bias)?;
        }
        if !self.logprobs.is_unset() {
            map.serialize_entry("logprobs", &self.logprobs)?;
        }
        if !self.top_logprobs.is_unset() {
            map.serialize_entry("top_logprobs", &self.top_logprobs)?;
        }
        if !self.max_tokens.is_unset() {
            map.serialize_entry("max_tokens", &self.max_tokens)?;
        }
        if !self.max_completion_tokens.is_unset() {
            map.serialize_entry("max_completion_tokens", &self.max_completion_tokens)?;
        }
        if !self.n.is_unset() {
            map.serialize_entry("n", &self.n)?;
        }
        if !self.presence_penalty.is_unset() {
            map.serialize_entry("presence_penalty", &self.presence_penalty)?;
        }
        if !self.response_format.is_unset() {
            map.serialize_entry("response_format", &self.response_format)?;
        }
        if !self.seed.is_unset() {
            map.serialize_entry("seed", &self.seed)?;
        }
        if !self.stop.is_unset() {
            map.serialize_entry("stop", &self.stop)?;
        }
        if !self.stream.is_unset() {
            map.serialize_entry("stream", &self.stream)?;
        }
        if !self.stream_options.is_unset() {
            map.serialize_entry("stream_options", &self.stream_options)?;
        }
        if !self.thinking.is_unset() {
            map.serialize_entry("thinking", &self.thinking)?;
        }
        if !self.temperature.is_unset() {
            map.serialize_entry("temperature", &self.temperature)?;
        }
        if !self.top_p.is_unset() {
            map.serialize_entry("top_p", &self.top_p)?;
        }
        if !self.tools.is_unset() {
            map.serialize_entry("tools", &self.tools)?;
        }
        if !self.tool_choice.is_unset() {
            map.serialize_entry("tool_choice", &self.tool_choice)?;
        }
        if !self.parallel_tool_calls.is_unset() {
            map.serialize_entry("parallel_tool_calls", &self.parallel_tool_calls)?;
        }
        if !self.user.is_unset() {
            map.serialize_entry("user", &self.user)?;
        }
        if !self.function_call.is_unset() {
            map.serialize_entry("function_call", &self.function_call)?;
        }
        if !self.functions.is_unset() {
            map.serialize_entry("functions", &self.functions)?;
        }
        map.serialize_entry("variables", &self.variables)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputCreatePromptCompletionRequestVariant1 {
    pub fn builder() -> GatewayInferenceInputCreatePromptCompletionRequestVariant1Builder {
        GatewayInferenceInputCreatePromptCompletionRequestVariant1Builder::default()
    }
    pub const SCHEMA: &'static str = "s002226";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCreatePromptCompletionRequestVariant1Builder {
    messages: Optional<Vec<GatewayInferenceInputChatCompletionRequestMessage>>,
    model: Optional<GatewayInferenceInputCreatePromptCompletionRequestVariant1Model>,
    frequency_penalty: Patch<FiniteNumber>,
    logit_bias: Patch<GatewayInferenceInputCreatePromptCompletionRequestVariant1LogitBias>,
    logprobs: Patch<bool>,
    top_logprobs: Patch<FiniteNumber>,
    max_tokens: Patch<FiniteNumber>,
    max_completion_tokens: Patch<FiniteNumber>,
    n: Patch<FiniteNumber>,
    presence_penalty: Patch<FiniteNumber>,
    response_format:
        Optional<GatewayInferenceInputCreatePromptCompletionRequestVariant1ResponseFormat>,
    seed: Patch<FiniteNumber>,
    stop: Patch<GatewayInferenceInputCreatePromptCompletionRequestVariant1Stop>,
    stream: Optional<bool>,
    stream_options: Patch<GatewayInferenceInputChatCompletionStreamOptions>,
    thinking: Patch<GatewayInferenceInputCreatePromptCompletionRequestVariant1Thinking>,
    temperature: Patch<FiniteNumber>,
    top_p: Patch<FiniteNumber>,
    tools: Optional<Vec<GatewayInferenceInputChatCompletionTool>>,
    tool_choice: Optional<GatewayInferenceInputChatCompletionToolChoiceOption>,
    parallel_tool_calls: Optional<GatewayInferenceInputParallelToolCalls>,
    user: Optional<String>,
    function_call: Optional<GatewayInferenceInputCreatePromptCompletionRequestVariant1FunctionCall>,
    functions: Optional<Vec<GatewayInferenceInputChatCompletionFunctions>>,
    variables: Option<GatewayInferenceInputCreatePromptCompletionRequestVariant1Variables>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputCreatePromptCompletionRequestVariant1Builder {
    pub fn messages(
        mut self,
        value: Optional<Vec<GatewayInferenceInputChatCompletionRequestMessage>>,
    ) -> Self {
        self.messages = value;
        self
    }
    pub fn model(
        mut self,
        value: Optional<GatewayInferenceInputCreatePromptCompletionRequestVariant1Model>,
    ) -> Self {
        self.model = value;
        self
    }
    pub fn frequency_penalty(mut self, value: Patch<FiniteNumber>) -> Self {
        self.frequency_penalty = value;
        self
    }
    pub fn logit_bias(
        mut self,
        value: Patch<GatewayInferenceInputCreatePromptCompletionRequestVariant1LogitBias>,
    ) -> Self {
        self.logit_bias = value;
        self
    }
    pub fn logprobs(mut self, value: Patch<bool>) -> Self {
        self.logprobs = value;
        self
    }
    pub fn top_logprobs(mut self, value: Patch<FiniteNumber>) -> Self {
        self.top_logprobs = value;
        self
    }
    pub fn max_tokens(mut self, value: Patch<FiniteNumber>) -> Self {
        self.max_tokens = value;
        self
    }
    pub fn max_completion_tokens(mut self, value: Patch<FiniteNumber>) -> Self {
        self.max_completion_tokens = value;
        self
    }
    pub fn n(mut self, value: Patch<FiniteNumber>) -> Self {
        self.n = value;
        self
    }
    pub fn presence_penalty(mut self, value: Patch<FiniteNumber>) -> Self {
        self.presence_penalty = value;
        self
    }
    pub fn response_format(
        mut self,
        value: Optional<GatewayInferenceInputCreatePromptCompletionRequestVariant1ResponseFormat>,
    ) -> Self {
        self.response_format = value;
        self
    }
    pub fn seed(mut self, value: Patch<FiniteNumber>) -> Self {
        self.seed = value;
        self
    }
    pub fn stop(
        mut self,
        value: Patch<GatewayInferenceInputCreatePromptCompletionRequestVariant1Stop>,
    ) -> Self {
        self.stop = value;
        self
    }
    pub fn stream(mut self, value: Optional<bool>) -> Self {
        self.stream = value;
        self
    }
    pub fn stream_options(
        mut self,
        value: Patch<GatewayInferenceInputChatCompletionStreamOptions>,
    ) -> Self {
        self.stream_options = value;
        self
    }
    pub fn thinking(
        mut self,
        value: Patch<GatewayInferenceInputCreatePromptCompletionRequestVariant1Thinking>,
    ) -> Self {
        self.thinking = value;
        self
    }
    pub fn temperature(mut self, value: Patch<FiniteNumber>) -> Self {
        self.temperature = value;
        self
    }
    pub fn top_p(mut self, value: Patch<FiniteNumber>) -> Self {
        self.top_p = value;
        self
    }
    pub fn tools(mut self, value: Optional<Vec<GatewayInferenceInputChatCompletionTool>>) -> Self {
        self.tools = value;
        self
    }
    pub fn tool_choice(
        mut self,
        value: Optional<GatewayInferenceInputChatCompletionToolChoiceOption>,
    ) -> Self {
        self.tool_choice = value;
        self
    }
    pub fn parallel_tool_calls(
        mut self,
        value: Optional<GatewayInferenceInputParallelToolCalls>,
    ) -> Self {
        self.parallel_tool_calls = value;
        self
    }
    pub fn user(mut self, value: Optional<String>) -> Self {
        self.user = value;
        self
    }
    pub fn function_call(
        mut self,
        value: Optional<GatewayInferenceInputCreatePromptCompletionRequestVariant1FunctionCall>,
    ) -> Self {
        self.function_call = value;
        self
    }
    pub fn functions(
        mut self,
        value: Optional<Vec<GatewayInferenceInputChatCompletionFunctions>>,
    ) -> Self {
        self.functions = value;
        self
    }
    pub fn variables(
        mut self,
        value: GatewayInferenceInputCreatePromptCompletionRequestVariant1Variables,
    ) -> Self {
        self.variables = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceInputCreatePromptCompletionRequestVariant1> {
        Ok(GatewayInferenceInputCreatePromptCompletionRequestVariant1 {
            messages: self.messages,
            model: self.model,
            frequency_penalty: self.frequency_penalty,
            logit_bias: self.logit_bias,
            logprobs: self.logprobs,
            top_logprobs: self.top_logprobs,
            max_tokens: self.max_tokens,
            max_completion_tokens: self.max_completion_tokens,
            n: self.n,
            presence_penalty: self.presence_penalty,
            response_format: self.response_format,
            seed: self.seed,
            stop: self.stop,
            stream: self.stream,
            stream_options: self.stream_options,
            thinking: self.thinking,
            temperature: self.temperature,
            top_p: self.top_p,
            tools: self.tools,
            tool_choice: self.tool_choice,
            parallel_tool_calls: self.parallel_tool_calls,
            user: self.user,
            function_call: self.function_call,
            functions: self.functions,
            variables: self
                .variables
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputCreatePromptCompletionRequestVariant1> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCreatePromptCompletionRequestVariant1::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptCompletionRequestVariant1Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreatePromptCompletionRequestVariant1Builder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptCompletionRequestVariant1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreatePromptCompletionRequestVariant1([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002466`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreatePromptCompletionRequestVariant1FunctionCall {
    Variant1(GatewayInferenceInputCreatePromptCompletionRequestVariant1FunctionCallVariant1),
    Variant2(GatewayInferenceInputChatCompletionFunctionCallOption),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputCreatePromptCompletionRequestVariant1FunctionCall {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceInputCreatePromptCompletionRequestVariant1FunctionCall([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s002467`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreatePromptCompletionRequestVariant1FunctionCallVariant1 {
    None,
    Auto,
    Unknown(String),
}
impl GatewayInferenceInputCreatePromptCompletionRequestVariant1FunctionCallVariant1 {
    pub fn as_str(&self) -> &str {
        match self {
            Self::None => "none",
            Self::Auto => "auto",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputCreatePromptCompletionRequestVariant1FunctionCallVariant1 {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de>
    for GatewayInferenceInputCreatePromptCompletionRequestVariant1FunctionCallVariant1
{
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "none" => Self::None,
            "auto" => Self::Auto,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptCompletionRequestVariant1FunctionCallVariant1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreatePromptCompletionRequestVariant1FunctionCallVariant1([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002353`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceInputCreatePromptCompletionRequestVariant1LogitBias(
    Intersection<
        GatewayInferenceInputCreatePromptCompletionRequestVariant1LogitBiasLeft,
        GatewayJsonObject,
    >,
);
impl GatewayInferenceInputCreatePromptCompletionRequestVariant1LogitBias {
    pub fn new(
        left: GatewayInferenceInputCreatePromptCompletionRequestVariant1LogitBiasLeft,
        right: GatewayJsonObject,
    ) -> crate::Result<Self> {
        Intersection::new(left, right).map(Self)
    }
    pub fn left(&self) -> &GatewayInferenceInputCreatePromptCompletionRequestVariant1LogitBiasLeft {
        self.0.left()
    }
    pub fn right(&self) -> &GatewayJsonObject {
        self.0.right()
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptCompletionRequestVariant1LogitBias {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceInputCreatePromptCompletionRequestVariant1LogitBias([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s002354`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCreatePromptCompletionRequestVariant1LogitBiasLeft {
    #[serde(flatten)]
    pub extensions: Extensions<OpenValue<FiniteNumber>>,
}
impl Serialize for GatewayInferenceInputCreatePromptCompletionRequestVariant1LogitBiasLeft {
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
impl GatewayInferenceInputCreatePromptCompletionRequestVariant1LogitBiasLeft {
    pub fn builder()
    -> GatewayInferenceInputCreatePromptCompletionRequestVariant1LogitBiasLeftBuilder {
        GatewayInferenceInputCreatePromptCompletionRequestVariant1LogitBiasLeftBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002354";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCreatePromptCompletionRequestVariant1LogitBiasLeftBuilder {
    extensions: Extensions<OpenValue<FiniteNumber>>,
}
impl GatewayInferenceInputCreatePromptCompletionRequestVariant1LogitBiasLeftBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: OpenValue<FiniteNumber>) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceInputCreatePromptCompletionRequestVariant1LogitBiasLeft>
    {
        Ok(
            GatewayInferenceInputCreatePromptCompletionRequestVariant1LogitBiasLeft {
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputCreatePromptCompletionRequestVariant1LogitBiasLeft>
    {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCreatePromptCompletionRequestVariant1LogitBiasLeft::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptCompletionRequestVariant1LogitBiasLeftBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreatePromptCompletionRequestVariant1LogitBiasLeftBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptCompletionRequestVariant1LogitBiasLeft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceInputCreatePromptCompletionRequestVariant1LogitBiasLeft([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s002315`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreatePromptCompletionRequestVariant1Model {
    Variant1(String),
    Variant2(GatewayInferenceInputCreatePromptCompletionRequestVariant1ModelVariant2),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputCreatePromptCompletionRequestVariant1Model {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreatePromptCompletionRequestVariant1Model([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002317`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreatePromptCompletionRequestVariant1ModelVariant2 {
    Gpt5,
    Gpt5Mini,
    Gpt5Nano,
    O4Mini,
    O3,
    O3Mini,
    O1,
    O1Mini,
    Gpt4o,
    Gpt4oMini,
    Gpt4o20240513,
    Gpt4Turbo,
    Gpt4Turbo20240409,
    Gpt40125Preview,
    Gpt4TurboPreview,
    Gpt41106Preview,
    Gpt4VisionPreview,
    Gpt4,
    Gpt40314,
    Gpt40613,
    Gpt432k,
    Gpt432k0314,
    Gpt432k0613,
    Gpt35Turbo,
    Gpt35Turbo16k,
    Gpt35Turbo0301,
    Gpt35Turbo0613,
    Gpt35Turbo1106,
    Gpt35Turbo0125,
    Gpt35Turbo16k0613,
    Unknown(String),
}
impl GatewayInferenceInputCreatePromptCompletionRequestVariant1ModelVariant2 {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Gpt5 => "gpt-5",
            Self::Gpt5Mini => "gpt-5-mini",
            Self::Gpt5Nano => "gpt-5-nano",
            Self::O4Mini => "o4-mini",
            Self::O3 => "o3",
            Self::O3Mini => "o3-mini",
            Self::O1 => "o1",
            Self::O1Mini => "o1-mini",
            Self::Gpt4o => "gpt-4o",
            Self::Gpt4oMini => "gpt-4o-mini",
            Self::Gpt4o20240513 => "gpt-4o-2024-05-13",
            Self::Gpt4Turbo => "gpt-4-turbo",
            Self::Gpt4Turbo20240409 => "gpt-4-turbo-2024-04-09",
            Self::Gpt40125Preview => "gpt-4-0125-preview",
            Self::Gpt4TurboPreview => "gpt-4-turbo-preview",
            Self::Gpt41106Preview => "gpt-4-1106-preview",
            Self::Gpt4VisionPreview => "gpt-4-vision-preview",
            Self::Gpt4 => "gpt-4",
            Self::Gpt40314 => "gpt-4-0314",
            Self::Gpt40613 => "gpt-4-0613",
            Self::Gpt432k => "gpt-4-32k",
            Self::Gpt432k0314 => "gpt-4-32k-0314",
            Self::Gpt432k0613 => "gpt-4-32k-0613",
            Self::Gpt35Turbo => "gpt-3.5-turbo",
            Self::Gpt35Turbo16k => "gpt-3.5-turbo-16k",
            Self::Gpt35Turbo0301 => "gpt-3.5-turbo-0301",
            Self::Gpt35Turbo0613 => "gpt-3.5-turbo-0613",
            Self::Gpt35Turbo1106 => "gpt-3.5-turbo-1106",
            Self::Gpt35Turbo0125 => "gpt-3.5-turbo-0125",
            Self::Gpt35Turbo16k0613 => "gpt-3.5-turbo-16k-0613",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputCreatePromptCompletionRequestVariant1ModelVariant2 {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de>
    for GatewayInferenceInputCreatePromptCompletionRequestVariant1ModelVariant2
{
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "gpt-5" => Self::Gpt5,
            "gpt-5-mini" => Self::Gpt5Mini,
            "gpt-5-nano" => Self::Gpt5Nano,
            "o4-mini" => Self::O4Mini,
            "o3" => Self::O3,
            "o3-mini" => Self::O3Mini,
            "o1" => Self::O1,
            "o1-mini" => Self::O1Mini,
            "gpt-4o" => Self::Gpt4o,
            "gpt-4o-mini" => Self::Gpt4oMini,
            "gpt-4o-2024-05-13" => Self::Gpt4o20240513,
            "gpt-4-turbo" => Self::Gpt4Turbo,
            "gpt-4-turbo-2024-04-09" => Self::Gpt4Turbo20240409,
            "gpt-4-0125-preview" => Self::Gpt40125Preview,
            "gpt-4-turbo-preview" => Self::Gpt4TurboPreview,
            "gpt-4-1106-preview" => Self::Gpt41106Preview,
            "gpt-4-vision-preview" => Self::Gpt4VisionPreview,
            "gpt-4" => Self::Gpt4,
            "gpt-4-0314" => Self::Gpt40314,
            "gpt-4-0613" => Self::Gpt40613,
            "gpt-4-32k" => Self::Gpt432k,
            "gpt-4-32k-0314" => Self::Gpt432k0314,
            "gpt-4-32k-0613" => Self::Gpt432k0613,
            "gpt-3.5-turbo" => Self::Gpt35Turbo,
            "gpt-3.5-turbo-16k" => Self::Gpt35Turbo16k,
            "gpt-3.5-turbo-0301" => Self::Gpt35Turbo0301,
            "gpt-3.5-turbo-0613" => Self::Gpt35Turbo0613,
            "gpt-3.5-turbo-1106" => Self::Gpt35Turbo1106,
            "gpt-3.5-turbo-0125" => Self::Gpt35Turbo0125,
            "gpt-3.5-turbo-16k-0613" => Self::Gpt35Turbo16k0613,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptCompletionRequestVariant1ModelVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceInputCreatePromptCompletionRequestVariant1ModelVariant2([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s002375`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreatePromptCompletionRequestVariant1ResponseFormat {
    Variant1(GatewayInferenceInputResponseFormatText),
    Variant2(GatewayInferenceInputResponseFormatJsonSchema),
    Variant3(GatewayInferenceInputResponseFormatJsonObject),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputCreatePromptCompletionRequestVariant1ResponseFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceInputCreatePromptCompletionRequestVariant1ResponseFormat([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s002404`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreatePromptCompletionRequestVariant1Stop {
    Variant1(Nullable<String>),
    Variant2(Vec<String>),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputCreatePromptCompletionRequestVariant1Stop {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreatePromptCompletionRequestVariant1Stop([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002414`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCreatePromptCompletionRequestVariant1Thinking {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputCreatePromptCompletionRequestVariant1ThinkingType,
    #[serde(rename = "budget_tokens", default)]
    pub budget_tokens: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputCreatePromptCompletionRequestVariant1Thinking {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "budget_tokens"];
        if self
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
        if !self.budget_tokens.is_unset() {
            map.serialize_entry("budget_tokens", &self.budget_tokens)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputCreatePromptCompletionRequestVariant1Thinking {
    pub fn builder() -> GatewayInferenceInputCreatePromptCompletionRequestVariant1ThinkingBuilder {
        GatewayInferenceInputCreatePromptCompletionRequestVariant1ThinkingBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002414";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCreatePromptCompletionRequestVariant1ThinkingBuilder {
    r#type: Option<GatewayInferenceInputCreatePromptCompletionRequestVariant1ThinkingType>,
    budget_tokens: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputCreatePromptCompletionRequestVariant1ThinkingBuilder {
    pub fn r#type(
        mut self,
        value: GatewayInferenceInputCreatePromptCompletionRequestVariant1ThinkingType,
    ) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn budget_tokens(mut self, value: Optional<FiniteNumber>) -> Self {
        self.budget_tokens = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceInputCreatePromptCompletionRequestVariant1Thinking> {
        Ok(
            GatewayInferenceInputCreatePromptCompletionRequestVariant1Thinking {
                r#type: self
                    .r#type
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                budget_tokens: self.budget_tokens,
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputCreatePromptCompletionRequestVariant1Thinking> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCreatePromptCompletionRequestVariant1Thinking::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptCompletionRequestVariant1ThinkingBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceInputCreatePromptCompletionRequestVariant1ThinkingBuilder([REDACTED])",
        )
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptCompletionRequestVariant1Thinking {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceInputCreatePromptCompletionRequestVariant1Thinking([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s002416`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreatePromptCompletionRequestVariant1ThinkingType {
    Enabled,
    Disabled,
    Unknown(String),
}
impl GatewayInferenceInputCreatePromptCompletionRequestVariant1ThinkingType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Enabled => "enabled",
            Self::Disabled => "disabled",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputCreatePromptCompletionRequestVariant1ThinkingType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de>
    for GatewayInferenceInputCreatePromptCompletionRequestVariant1ThinkingType
{
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "enabled" => Self::Enabled,
            "disabled" => Self::Disabled,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptCompletionRequestVariant1ThinkingType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceInputCreatePromptCompletionRequestVariant1ThinkingType([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s002483`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceInputCreatePromptCompletionRequestVariant1Variables(
    Intersection<
        GatewayInferenceInputCreatePromptCompletionRequestVariant1VariablesLeft,
        GatewayJsonObject,
    >,
);
impl GatewayInferenceInputCreatePromptCompletionRequestVariant1Variables {
    pub fn new(
        left: GatewayInferenceInputCreatePromptCompletionRequestVariant1VariablesLeft,
        right: GatewayJsonObject,
    ) -> crate::Result<Self> {
        Intersection::new(left, right).map(Self)
    }
    pub fn left(&self) -> &GatewayInferenceInputCreatePromptCompletionRequestVariant1VariablesLeft {
        self.0.left()
    }
    pub fn right(&self) -> &GatewayJsonObject {
        self.0.right()
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptCompletionRequestVariant1Variables {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceInputCreatePromptCompletionRequestVariant1Variables([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s002484`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCreatePromptCompletionRequestVariant1VariablesLeft {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputCreatePromptCompletionRequestVariant1VariablesLeft {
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
impl GatewayInferenceInputCreatePromptCompletionRequestVariant1VariablesLeft {
    pub fn builder()
    -> GatewayInferenceInputCreatePromptCompletionRequestVariant1VariablesLeftBuilder {
        GatewayInferenceInputCreatePromptCompletionRequestVariant1VariablesLeftBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002484";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCreatePromptCompletionRequestVariant1VariablesLeftBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputCreatePromptCompletionRequestVariant1VariablesLeftBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceInputCreatePromptCompletionRequestVariant1VariablesLeft>
    {
        Ok(
            GatewayInferenceInputCreatePromptCompletionRequestVariant1VariablesLeft {
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputCreatePromptCompletionRequestVariant1VariablesLeft>
    {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCreatePromptCompletionRequestVariant1VariablesLeft::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptCompletionRequestVariant1VariablesLeftBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreatePromptCompletionRequestVariant1VariablesLeftBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptCompletionRequestVariant1VariablesLeft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceInputCreatePromptCompletionRequestVariant1VariablesLeft([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s002485`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCreatePromptCompletionRequestVariant2 {
    #[serde(rename = "model", default)]
    pub model: Optional<GatewayInferenceInputCreatePromptCompletionRequestVariant2Model>,
    #[serde(rename = "prompt", default)]
    pub prompt: Patch<GatewayInferenceInputCreatePromptCompletionRequestVariant2Prompt>,
    #[serde(rename = "best_of", default)]
    pub best_of: Patch<FiniteNumber>,
    #[serde(rename = "echo", default)]
    pub echo: Patch<bool>,
    #[serde(rename = "frequency_penalty", default)]
    pub frequency_penalty: Patch<FiniteNumber>,
    #[serde(rename = "logit_bias", default)]
    pub logit_bias: Patch<GatewayInferenceInputCreatePromptCompletionRequestVariant2LogitBias>,
    #[serde(rename = "logprobs", default)]
    pub logprobs: Patch<FiniteNumber>,
    #[serde(rename = "max_tokens", default)]
    pub max_tokens: Patch<FiniteNumber>,
    #[serde(rename = "n", default)]
    pub n: Patch<FiniteNumber>,
    #[serde(rename = "presence_penalty", default)]
    pub presence_penalty: Patch<FiniteNumber>,
    #[serde(rename = "seed", default)]
    pub seed: Patch<FiniteNumber>,
    #[serde(rename = "stop", default)]
    pub stop: Patch<GatewayInferenceInputCreatePromptCompletionRequestVariant2Stop>,
    #[serde(rename = "stream", default)]
    pub stream: Optional<bool>,
    #[serde(rename = "stream_options", default)]
    pub stream_options: Patch<GatewayInferenceInputChatCompletionStreamOptions>,
    #[serde(rename = "suffix", default)]
    pub suffix: Patch<String>,
    #[serde(rename = "temperature", default)]
    pub temperature: Patch<FiniteNumber>,
    #[serde(rename = "top_p", default)]
    pub top_p: Patch<FiniteNumber>,
    #[serde(rename = "user", default)]
    pub user: Optional<String>,
    #[serde(rename = "variables")]
    pub variables: GatewayInferenceInputCreatePromptCompletionRequestVariant2Variables,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputCreatePromptCompletionRequestVariant2 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "model",
            "prompt",
            "best_of",
            "echo",
            "frequency_penalty",
            "logit_bias",
            "logprobs",
            "max_tokens",
            "n",
            "presence_penalty",
            "seed",
            "stop",
            "stream",
            "stream_options",
            "suffix",
            "temperature",
            "top_p",
            "user",
            "variables",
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
        if !self.model.is_unset() {
            map.serialize_entry("model", &self.model)?;
        }
        if !self.prompt.is_unset() {
            map.serialize_entry("prompt", &self.prompt)?;
        }
        if !self.best_of.is_unset() {
            map.serialize_entry("best_of", &self.best_of)?;
        }
        if !self.echo.is_unset() {
            map.serialize_entry("echo", &self.echo)?;
        }
        if !self.frequency_penalty.is_unset() {
            map.serialize_entry("frequency_penalty", &self.frequency_penalty)?;
        }
        if !self.logit_bias.is_unset() {
            map.serialize_entry("logit_bias", &self.logit_bias)?;
        }
        if !self.logprobs.is_unset() {
            map.serialize_entry("logprobs", &self.logprobs)?;
        }
        if !self.max_tokens.is_unset() {
            map.serialize_entry("max_tokens", &self.max_tokens)?;
        }
        if !self.n.is_unset() {
            map.serialize_entry("n", &self.n)?;
        }
        if !self.presence_penalty.is_unset() {
            map.serialize_entry("presence_penalty", &self.presence_penalty)?;
        }
        if !self.seed.is_unset() {
            map.serialize_entry("seed", &self.seed)?;
        }
        if !self.stop.is_unset() {
            map.serialize_entry("stop", &self.stop)?;
        }
        if !self.stream.is_unset() {
            map.serialize_entry("stream", &self.stream)?;
        }
        if !self.stream_options.is_unset() {
            map.serialize_entry("stream_options", &self.stream_options)?;
        }
        if !self.suffix.is_unset() {
            map.serialize_entry("suffix", &self.suffix)?;
        }
        if !self.temperature.is_unset() {
            map.serialize_entry("temperature", &self.temperature)?;
        }
        if !self.top_p.is_unset() {
            map.serialize_entry("top_p", &self.top_p)?;
        }
        if !self.user.is_unset() {
            map.serialize_entry("user", &self.user)?;
        }
        map.serialize_entry("variables", &self.variables)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputCreatePromptCompletionRequestVariant2 {
    pub fn builder() -> GatewayInferenceInputCreatePromptCompletionRequestVariant2Builder {
        GatewayInferenceInputCreatePromptCompletionRequestVariant2Builder::default()
    }
    pub const SCHEMA: &'static str = "s002485";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCreatePromptCompletionRequestVariant2Builder {
    model: Optional<GatewayInferenceInputCreatePromptCompletionRequestVariant2Model>,
    prompt: Patch<GatewayInferenceInputCreatePromptCompletionRequestVariant2Prompt>,
    best_of: Patch<FiniteNumber>,
    echo: Patch<bool>,
    frequency_penalty: Patch<FiniteNumber>,
    logit_bias: Patch<GatewayInferenceInputCreatePromptCompletionRequestVariant2LogitBias>,
    logprobs: Patch<FiniteNumber>,
    max_tokens: Patch<FiniteNumber>,
    n: Patch<FiniteNumber>,
    presence_penalty: Patch<FiniteNumber>,
    seed: Patch<FiniteNumber>,
    stop: Patch<GatewayInferenceInputCreatePromptCompletionRequestVariant2Stop>,
    stream: Optional<bool>,
    stream_options: Patch<GatewayInferenceInputChatCompletionStreamOptions>,
    suffix: Patch<String>,
    temperature: Patch<FiniteNumber>,
    top_p: Patch<FiniteNumber>,
    user: Optional<String>,
    variables: Option<GatewayInferenceInputCreatePromptCompletionRequestVariant2Variables>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputCreatePromptCompletionRequestVariant2Builder {
    pub fn model(
        mut self,
        value: Optional<GatewayInferenceInputCreatePromptCompletionRequestVariant2Model>,
    ) -> Self {
        self.model = value;
        self
    }
    pub fn prompt(
        mut self,
        value: Patch<GatewayInferenceInputCreatePromptCompletionRequestVariant2Prompt>,
    ) -> Self {
        self.prompt = value;
        self
    }
    pub fn best_of(mut self, value: Patch<FiniteNumber>) -> Self {
        self.best_of = value;
        self
    }
    pub fn echo(mut self, value: Patch<bool>) -> Self {
        self.echo = value;
        self
    }
    pub fn frequency_penalty(mut self, value: Patch<FiniteNumber>) -> Self {
        self.frequency_penalty = value;
        self
    }
    pub fn logit_bias(
        mut self,
        value: Patch<GatewayInferenceInputCreatePromptCompletionRequestVariant2LogitBias>,
    ) -> Self {
        self.logit_bias = value;
        self
    }
    pub fn logprobs(mut self, value: Patch<FiniteNumber>) -> Self {
        self.logprobs = value;
        self
    }
    pub fn max_tokens(mut self, value: Patch<FiniteNumber>) -> Self {
        self.max_tokens = value;
        self
    }
    pub fn n(mut self, value: Patch<FiniteNumber>) -> Self {
        self.n = value;
        self
    }
    pub fn presence_penalty(mut self, value: Patch<FiniteNumber>) -> Self {
        self.presence_penalty = value;
        self
    }
    pub fn seed(mut self, value: Patch<FiniteNumber>) -> Self {
        self.seed = value;
        self
    }
    pub fn stop(
        mut self,
        value: Patch<GatewayInferenceInputCreatePromptCompletionRequestVariant2Stop>,
    ) -> Self {
        self.stop = value;
        self
    }
    pub fn stream(mut self, value: Optional<bool>) -> Self {
        self.stream = value;
        self
    }
    pub fn stream_options(
        mut self,
        value: Patch<GatewayInferenceInputChatCompletionStreamOptions>,
    ) -> Self {
        self.stream_options = value;
        self
    }
    pub fn suffix(mut self, value: Patch<String>) -> Self {
        self.suffix = value;
        self
    }
    pub fn temperature(mut self, value: Patch<FiniteNumber>) -> Self {
        self.temperature = value;
        self
    }
    pub fn top_p(mut self, value: Patch<FiniteNumber>) -> Self {
        self.top_p = value;
        self
    }
    pub fn user(mut self, value: Optional<String>) -> Self {
        self.user = value;
        self
    }
    pub fn variables(
        mut self,
        value: GatewayInferenceInputCreatePromptCompletionRequestVariant2Variables,
    ) -> Self {
        self.variables = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceInputCreatePromptCompletionRequestVariant2> {
        Ok(GatewayInferenceInputCreatePromptCompletionRequestVariant2 {
            model: self.model,
            prompt: self.prompt,
            best_of: self.best_of,
            echo: self.echo,
            frequency_penalty: self.frequency_penalty,
            logit_bias: self.logit_bias,
            logprobs: self.logprobs,
            max_tokens: self.max_tokens,
            n: self.n,
            presence_penalty: self.presence_penalty,
            seed: self.seed,
            stop: self.stop,
            stream: self.stream,
            stream_options: self.stream_options,
            suffix: self.suffix,
            temperature: self.temperature,
            top_p: self.top_p,
            user: self.user,
            variables: self
                .variables
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputCreatePromptCompletionRequestVariant2> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCreatePromptCompletionRequestVariant2::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptCompletionRequestVariant2Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreatePromptCompletionRequestVariant2Builder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptCompletionRequestVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreatePromptCompletionRequestVariant2([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002516`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceInputCreatePromptCompletionRequestVariant2LogitBias(
    Intersection<
        GatewayInferenceInputCreatePromptCompletionRequestVariant2LogitBiasLeft,
        GatewayJsonObject,
    >,
);
impl GatewayInferenceInputCreatePromptCompletionRequestVariant2LogitBias {
    pub fn new(
        left: GatewayInferenceInputCreatePromptCompletionRequestVariant2LogitBiasLeft,
        right: GatewayJsonObject,
    ) -> crate::Result<Self> {
        Intersection::new(left, right).map(Self)
    }
    pub fn left(&self) -> &GatewayInferenceInputCreatePromptCompletionRequestVariant2LogitBiasLeft {
        self.0.left()
    }
    pub fn right(&self) -> &GatewayJsonObject {
        self.0.right()
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptCompletionRequestVariant2LogitBias {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceInputCreatePromptCompletionRequestVariant2LogitBias([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s002517`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCreatePromptCompletionRequestVariant2LogitBiasLeft {
    #[serde(flatten)]
    pub extensions: Extensions<OpenValue<FiniteNumber>>,
}
impl Serialize for GatewayInferenceInputCreatePromptCompletionRequestVariant2LogitBiasLeft {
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
impl GatewayInferenceInputCreatePromptCompletionRequestVariant2LogitBiasLeft {
    pub fn builder()
    -> GatewayInferenceInputCreatePromptCompletionRequestVariant2LogitBiasLeftBuilder {
        GatewayInferenceInputCreatePromptCompletionRequestVariant2LogitBiasLeftBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002517";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCreatePromptCompletionRequestVariant2LogitBiasLeftBuilder {
    extensions: Extensions<OpenValue<FiniteNumber>>,
}
impl GatewayInferenceInputCreatePromptCompletionRequestVariant2LogitBiasLeftBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: OpenValue<FiniteNumber>) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceInputCreatePromptCompletionRequestVariant2LogitBiasLeft>
    {
        Ok(
            GatewayInferenceInputCreatePromptCompletionRequestVariant2LogitBiasLeft {
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputCreatePromptCompletionRequestVariant2LogitBiasLeft>
    {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCreatePromptCompletionRequestVariant2LogitBiasLeft::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptCompletionRequestVariant2LogitBiasLeftBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreatePromptCompletionRequestVariant2LogitBiasLeftBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptCompletionRequestVariant2LogitBiasLeft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceInputCreatePromptCompletionRequestVariant2LogitBiasLeft([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s002488`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreatePromptCompletionRequestVariant2Model {
    Variant1(String),
    Variant2(GatewayInferenceInputCreatePromptCompletionRequestVariant2ModelVariant2),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputCreatePromptCompletionRequestVariant2Model {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreatePromptCompletionRequestVariant2Model([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002490`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreatePromptCompletionRequestVariant2ModelVariant2 {
    Gpt35TurboInstruct,
    Davinci002,
    Babbage002,
    Unknown(String),
}
impl GatewayInferenceInputCreatePromptCompletionRequestVariant2ModelVariant2 {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Gpt35TurboInstruct => "gpt-3.5-turbo-instruct",
            Self::Davinci002 => "davinci-002",
            Self::Babbage002 => "babbage-002",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputCreatePromptCompletionRequestVariant2ModelVariant2 {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de>
    for GatewayInferenceInputCreatePromptCompletionRequestVariant2ModelVariant2
{
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "gpt-3.5-turbo-instruct" => Self::Gpt35TurboInstruct,
            "davinci-002" => Self::Davinci002,
            "babbage-002" => Self::Babbage002,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptCompletionRequestVariant2ModelVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceInputCreatePromptCompletionRequestVariant2ModelVariant2([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s002496`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreatePromptCompletionRequestVariant2Prompt {
    Variant1(String),
    Variant2(Vec<String>),
    Variant3(Vec<FiniteNumber>),
    Variant4(Vec<Vec<FiniteNumber>>),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputCreatePromptCompletionRequestVariant2Prompt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreatePromptCompletionRequestVariant2Prompt([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002536`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreatePromptCompletionRequestVariant2Stop {
    Variant1(Nullable<String>),
    Variant2(Vec<String>),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputCreatePromptCompletionRequestVariant2Stop {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreatePromptCompletionRequestVariant2Stop([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002555`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceInputCreatePromptCompletionRequestVariant2Variables(
    Intersection<
        GatewayInferenceInputCreatePromptCompletionRequestVariant2VariablesLeft,
        GatewayJsonObject,
    >,
);
impl GatewayInferenceInputCreatePromptCompletionRequestVariant2Variables {
    pub fn new(
        left: GatewayInferenceInputCreatePromptCompletionRequestVariant2VariablesLeft,
        right: GatewayJsonObject,
    ) -> crate::Result<Self> {
        Intersection::new(left, right).map(Self)
    }
    pub fn left(&self) -> &GatewayInferenceInputCreatePromptCompletionRequestVariant2VariablesLeft {
        self.0.left()
    }
    pub fn right(&self) -> &GatewayJsonObject {
        self.0.right()
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptCompletionRequestVariant2Variables {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceInputCreatePromptCompletionRequestVariant2Variables([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s002556`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCreatePromptCompletionRequestVariant2VariablesLeft {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputCreatePromptCompletionRequestVariant2VariablesLeft {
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
impl GatewayInferenceInputCreatePromptCompletionRequestVariant2VariablesLeft {
    pub fn builder()
    -> GatewayInferenceInputCreatePromptCompletionRequestVariant2VariablesLeftBuilder {
        GatewayInferenceInputCreatePromptCompletionRequestVariant2VariablesLeftBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002556";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCreatePromptCompletionRequestVariant2VariablesLeftBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputCreatePromptCompletionRequestVariant2VariablesLeftBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceInputCreatePromptCompletionRequestVariant2VariablesLeft>
    {
        Ok(
            GatewayInferenceInputCreatePromptCompletionRequestVariant2VariablesLeft {
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputCreatePromptCompletionRequestVariant2VariablesLeft>
    {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCreatePromptCompletionRequestVariant2VariablesLeft::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptCompletionRequestVariant2VariablesLeftBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreatePromptCompletionRequestVariant2VariablesLeftBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptCompletionRequestVariant2VariablesLeft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceInputCreatePromptCompletionRequestVariant2VariablesLeft([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s002726`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreatePromptRenderRequest {
    Variant1(GatewayInferenceInputCreatePromptRenderRequestVariant1),
    Variant2(GatewayInferenceInputCreatePromptRenderRequestVariant2),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputCreatePromptRenderRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreatePromptRenderRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002728`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCreatePromptRenderRequestVariant1 {
    #[serde(rename = "messages", default)]
    pub messages: Optional<Vec<GatewayInferenceInputChatCompletionRequestMessage>>,
    #[serde(rename = "model", default)]
    pub model: Optional<GatewayInferenceInputCreatePromptRenderRequestVariant1Model>,
    #[serde(rename = "frequency_penalty", default)]
    pub frequency_penalty: Patch<FiniteNumber>,
    #[serde(rename = "logit_bias", default)]
    pub logit_bias: Patch<GatewayInferenceInputCreatePromptRenderRequestVariant1LogitBias>,
    #[serde(rename = "logprobs", default)]
    pub logprobs: Patch<bool>,
    #[serde(rename = "top_logprobs", default)]
    pub top_logprobs: Patch<FiniteNumber>,
    #[serde(rename = "max_tokens", default)]
    pub max_tokens: Patch<FiniteNumber>,
    #[serde(rename = "max_completion_tokens", default)]
    pub max_completion_tokens: Patch<FiniteNumber>,
    #[serde(rename = "n", default)]
    pub n: Patch<FiniteNumber>,
    #[serde(rename = "presence_penalty", default)]
    pub presence_penalty: Patch<FiniteNumber>,
    #[serde(rename = "response_format", default)]
    pub response_format:
        Optional<GatewayInferenceInputCreatePromptRenderRequestVariant1ResponseFormat>,
    #[serde(rename = "seed", default)]
    pub seed: Patch<FiniteNumber>,
    #[serde(rename = "stop", default)]
    pub stop: Patch<GatewayInferenceInputCreatePromptRenderRequestVariant1Stop>,
    #[serde(rename = "stream", default)]
    pub stream: Patch<bool>,
    #[serde(rename = "stream_options", default)]
    pub stream_options: Patch<GatewayInferenceInputChatCompletionStreamOptions>,
    #[serde(rename = "thinking", default)]
    pub thinking: Patch<GatewayInferenceInputCreatePromptRenderRequestVariant1Thinking>,
    #[serde(rename = "temperature", default)]
    pub temperature: Patch<FiniteNumber>,
    #[serde(rename = "top_p", default)]
    pub top_p: Patch<FiniteNumber>,
    #[serde(rename = "tools", default)]
    pub tools: Optional<Vec<GatewayInferenceInputChatCompletionTool>>,
    #[serde(rename = "tool_choice", default)]
    pub tool_choice: Optional<GatewayInferenceInputChatCompletionToolChoiceOption>,
    #[serde(rename = "parallel_tool_calls", default)]
    pub parallel_tool_calls: Optional<GatewayInferenceInputParallelToolCalls>,
    #[serde(rename = "user", default)]
    pub user: Optional<String>,
    #[serde(rename = "function_call", default)]
    pub function_call: Optional<GatewayInferenceInputCreatePromptRenderRequestVariant1FunctionCall>,
    #[serde(rename = "functions", default)]
    pub functions: Optional<Vec<GatewayInferenceInputChatCompletionFunctions>>,
    #[serde(rename = "variables")]
    pub variables: GatewayInferenceInputCreatePromptRenderRequestVariant1Variables,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputCreatePromptRenderRequestVariant1 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "messages",
            "model",
            "frequency_penalty",
            "logit_bias",
            "logprobs",
            "top_logprobs",
            "max_tokens",
            "max_completion_tokens",
            "n",
            "presence_penalty",
            "response_format",
            "seed",
            "stop",
            "stream",
            "stream_options",
            "thinking",
            "temperature",
            "top_p",
            "tools",
            "tool_choice",
            "parallel_tool_calls",
            "user",
            "function_call",
            "functions",
            "variables",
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
        if !self.messages.is_unset() {
            map.serialize_entry("messages", &self.messages)?;
        }
        if !self.model.is_unset() {
            map.serialize_entry("model", &self.model)?;
        }
        if !self.frequency_penalty.is_unset() {
            map.serialize_entry("frequency_penalty", &self.frequency_penalty)?;
        }
        if !self.logit_bias.is_unset() {
            map.serialize_entry("logit_bias", &self.logit_bias)?;
        }
        if !self.logprobs.is_unset() {
            map.serialize_entry("logprobs", &self.logprobs)?;
        }
        if !self.top_logprobs.is_unset() {
            map.serialize_entry("top_logprobs", &self.top_logprobs)?;
        }
        if !self.max_tokens.is_unset() {
            map.serialize_entry("max_tokens", &self.max_tokens)?;
        }
        if !self.max_completion_tokens.is_unset() {
            map.serialize_entry("max_completion_tokens", &self.max_completion_tokens)?;
        }
        if !self.n.is_unset() {
            map.serialize_entry("n", &self.n)?;
        }
        if !self.presence_penalty.is_unset() {
            map.serialize_entry("presence_penalty", &self.presence_penalty)?;
        }
        if !self.response_format.is_unset() {
            map.serialize_entry("response_format", &self.response_format)?;
        }
        if !self.seed.is_unset() {
            map.serialize_entry("seed", &self.seed)?;
        }
        if !self.stop.is_unset() {
            map.serialize_entry("stop", &self.stop)?;
        }
        if !self.stream.is_unset() {
            map.serialize_entry("stream", &self.stream)?;
        }
        if !self.stream_options.is_unset() {
            map.serialize_entry("stream_options", &self.stream_options)?;
        }
        if !self.thinking.is_unset() {
            map.serialize_entry("thinking", &self.thinking)?;
        }
        if !self.temperature.is_unset() {
            map.serialize_entry("temperature", &self.temperature)?;
        }
        if !self.top_p.is_unset() {
            map.serialize_entry("top_p", &self.top_p)?;
        }
        if !self.tools.is_unset() {
            map.serialize_entry("tools", &self.tools)?;
        }
        if !self.tool_choice.is_unset() {
            map.serialize_entry("tool_choice", &self.tool_choice)?;
        }
        if !self.parallel_tool_calls.is_unset() {
            map.serialize_entry("parallel_tool_calls", &self.parallel_tool_calls)?;
        }
        if !self.user.is_unset() {
            map.serialize_entry("user", &self.user)?;
        }
        if !self.function_call.is_unset() {
            map.serialize_entry("function_call", &self.function_call)?;
        }
        if !self.functions.is_unset() {
            map.serialize_entry("functions", &self.functions)?;
        }
        map.serialize_entry("variables", &self.variables)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputCreatePromptRenderRequestVariant1 {
    pub fn builder() -> GatewayInferenceInputCreatePromptRenderRequestVariant1Builder {
        GatewayInferenceInputCreatePromptRenderRequestVariant1Builder::default()
    }
    pub const SCHEMA: &'static str = "s002728";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCreatePromptRenderRequestVariant1Builder {
    messages: Optional<Vec<GatewayInferenceInputChatCompletionRequestMessage>>,
    model: Optional<GatewayInferenceInputCreatePromptRenderRequestVariant1Model>,
    frequency_penalty: Patch<FiniteNumber>,
    logit_bias: Patch<GatewayInferenceInputCreatePromptRenderRequestVariant1LogitBias>,
    logprobs: Patch<bool>,
    top_logprobs: Patch<FiniteNumber>,
    max_tokens: Patch<FiniteNumber>,
    max_completion_tokens: Patch<FiniteNumber>,
    n: Patch<FiniteNumber>,
    presence_penalty: Patch<FiniteNumber>,
    response_format: Optional<GatewayInferenceInputCreatePromptRenderRequestVariant1ResponseFormat>,
    seed: Patch<FiniteNumber>,
    stop: Patch<GatewayInferenceInputCreatePromptRenderRequestVariant1Stop>,
    stream: Patch<bool>,
    stream_options: Patch<GatewayInferenceInputChatCompletionStreamOptions>,
    thinking: Patch<GatewayInferenceInputCreatePromptRenderRequestVariant1Thinking>,
    temperature: Patch<FiniteNumber>,
    top_p: Patch<FiniteNumber>,
    tools: Optional<Vec<GatewayInferenceInputChatCompletionTool>>,
    tool_choice: Optional<GatewayInferenceInputChatCompletionToolChoiceOption>,
    parallel_tool_calls: Optional<GatewayInferenceInputParallelToolCalls>,
    user: Optional<String>,
    function_call: Optional<GatewayInferenceInputCreatePromptRenderRequestVariant1FunctionCall>,
    functions: Optional<Vec<GatewayInferenceInputChatCompletionFunctions>>,
    variables: Option<GatewayInferenceInputCreatePromptRenderRequestVariant1Variables>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputCreatePromptRenderRequestVariant1Builder {
    pub fn messages(
        mut self,
        value: Optional<Vec<GatewayInferenceInputChatCompletionRequestMessage>>,
    ) -> Self {
        self.messages = value;
        self
    }
    pub fn model(
        mut self,
        value: Optional<GatewayInferenceInputCreatePromptRenderRequestVariant1Model>,
    ) -> Self {
        self.model = value;
        self
    }
    pub fn frequency_penalty(mut self, value: Patch<FiniteNumber>) -> Self {
        self.frequency_penalty = value;
        self
    }
    pub fn logit_bias(
        mut self,
        value: Patch<GatewayInferenceInputCreatePromptRenderRequestVariant1LogitBias>,
    ) -> Self {
        self.logit_bias = value;
        self
    }
    pub fn logprobs(mut self, value: Patch<bool>) -> Self {
        self.logprobs = value;
        self
    }
    pub fn top_logprobs(mut self, value: Patch<FiniteNumber>) -> Self {
        self.top_logprobs = value;
        self
    }
    pub fn max_tokens(mut self, value: Patch<FiniteNumber>) -> Self {
        self.max_tokens = value;
        self
    }
    pub fn max_completion_tokens(mut self, value: Patch<FiniteNumber>) -> Self {
        self.max_completion_tokens = value;
        self
    }
    pub fn n(mut self, value: Patch<FiniteNumber>) -> Self {
        self.n = value;
        self
    }
    pub fn presence_penalty(mut self, value: Patch<FiniteNumber>) -> Self {
        self.presence_penalty = value;
        self
    }
    pub fn response_format(
        mut self,
        value: Optional<GatewayInferenceInputCreatePromptRenderRequestVariant1ResponseFormat>,
    ) -> Self {
        self.response_format = value;
        self
    }
    pub fn seed(mut self, value: Patch<FiniteNumber>) -> Self {
        self.seed = value;
        self
    }
    pub fn stop(
        mut self,
        value: Patch<GatewayInferenceInputCreatePromptRenderRequestVariant1Stop>,
    ) -> Self {
        self.stop = value;
        self
    }
    pub fn stream(mut self, value: Patch<bool>) -> Self {
        self.stream = value;
        self
    }
    pub fn stream_options(
        mut self,
        value: Patch<GatewayInferenceInputChatCompletionStreamOptions>,
    ) -> Self {
        self.stream_options = value;
        self
    }
    pub fn thinking(
        mut self,
        value: Patch<GatewayInferenceInputCreatePromptRenderRequestVariant1Thinking>,
    ) -> Self {
        self.thinking = value;
        self
    }
    pub fn temperature(mut self, value: Patch<FiniteNumber>) -> Self {
        self.temperature = value;
        self
    }
    pub fn top_p(mut self, value: Patch<FiniteNumber>) -> Self {
        self.top_p = value;
        self
    }
    pub fn tools(mut self, value: Optional<Vec<GatewayInferenceInputChatCompletionTool>>) -> Self {
        self.tools = value;
        self
    }
    pub fn tool_choice(
        mut self,
        value: Optional<GatewayInferenceInputChatCompletionToolChoiceOption>,
    ) -> Self {
        self.tool_choice = value;
        self
    }
    pub fn parallel_tool_calls(
        mut self,
        value: Optional<GatewayInferenceInputParallelToolCalls>,
    ) -> Self {
        self.parallel_tool_calls = value;
        self
    }
    pub fn user(mut self, value: Optional<String>) -> Self {
        self.user = value;
        self
    }
    pub fn function_call(
        mut self,
        value: Optional<GatewayInferenceInputCreatePromptRenderRequestVariant1FunctionCall>,
    ) -> Self {
        self.function_call = value;
        self
    }
    pub fn functions(
        mut self,
        value: Optional<Vec<GatewayInferenceInputChatCompletionFunctions>>,
    ) -> Self {
        self.functions = value;
        self
    }
    pub fn variables(
        mut self,
        value: GatewayInferenceInputCreatePromptRenderRequestVariant1Variables,
    ) -> Self {
        self.variables = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputCreatePromptRenderRequestVariant1> {
        Ok(GatewayInferenceInputCreatePromptRenderRequestVariant1 {
            messages: self.messages,
            model: self.model,
            frequency_penalty: self.frequency_penalty,
            logit_bias: self.logit_bias,
            logprobs: self.logprobs,
            top_logprobs: self.top_logprobs,
            max_tokens: self.max_tokens,
            max_completion_tokens: self.max_completion_tokens,
            n: self.n,
            presence_penalty: self.presence_penalty,
            response_format: self.response_format,
            seed: self.seed,
            stop: self.stop,
            stream: self.stream,
            stream_options: self.stream_options,
            thinking: self.thinking,
            temperature: self.temperature,
            top_p: self.top_p,
            tools: self.tools,
            tool_choice: self.tool_choice,
            parallel_tool_calls: self.parallel_tool_calls,
            user: self.user,
            function_call: self.function_call,
            functions: self.functions,
            variables: self
                .variables
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputCreatePromptRenderRequestVariant1> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCreatePromptRenderRequestVariant1::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptRenderRequestVariant1Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreatePromptRenderRequestVariant1Builder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptRenderRequestVariant1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreatePromptRenderRequestVariant1([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002829`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreatePromptRenderRequestVariant1FunctionCall {
    Variant1(GatewayInferenceInputCreatePromptRenderRequestVariant1FunctionCallVariant1),
    Variant2(GatewayInferenceInputChatCompletionFunctionCallOption),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputCreatePromptRenderRequestVariant1FunctionCall {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceInputCreatePromptRenderRequestVariant1FunctionCall([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s002830`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreatePromptRenderRequestVariant1FunctionCallVariant1 {
    None,
    Auto,
    Unknown(String),
}
impl GatewayInferenceInputCreatePromptRenderRequestVariant1FunctionCallVariant1 {
    pub fn as_str(&self) -> &str {
        match self {
            Self::None => "none",
            Self::Auto => "auto",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputCreatePromptRenderRequestVariant1FunctionCallVariant1 {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de>
    for GatewayInferenceInputCreatePromptRenderRequestVariant1FunctionCallVariant1
{
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "none" => Self::None,
            "auto" => Self::Auto,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptRenderRequestVariant1FunctionCallVariant1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreatePromptRenderRequestVariant1FunctionCallVariant1([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002771`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceInputCreatePromptRenderRequestVariant1LogitBias(
    Intersection<
        GatewayInferenceInputCreatePromptRenderRequestVariant1LogitBiasLeft,
        GatewayJsonObject,
    >,
);
impl GatewayInferenceInputCreatePromptRenderRequestVariant1LogitBias {
    pub fn new(
        left: GatewayInferenceInputCreatePromptRenderRequestVariant1LogitBiasLeft,
        right: GatewayJsonObject,
    ) -> crate::Result<Self> {
        Intersection::new(left, right).map(Self)
    }
    pub fn left(&self) -> &GatewayInferenceInputCreatePromptRenderRequestVariant1LogitBiasLeft {
        self.0.left()
    }
    pub fn right(&self) -> &GatewayJsonObject {
        self.0.right()
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptRenderRequestVariant1LogitBias {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreatePromptRenderRequestVariant1LogitBias([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002772`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCreatePromptRenderRequestVariant1LogitBiasLeft {
    #[serde(flatten)]
    pub extensions: Extensions<OpenValue<FiniteNumber>>,
}
impl Serialize for GatewayInferenceInputCreatePromptRenderRequestVariant1LogitBiasLeft {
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
impl GatewayInferenceInputCreatePromptRenderRequestVariant1LogitBiasLeft {
    pub fn builder() -> GatewayInferenceInputCreatePromptRenderRequestVariant1LogitBiasLeftBuilder {
        GatewayInferenceInputCreatePromptRenderRequestVariant1LogitBiasLeftBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002772";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCreatePromptRenderRequestVariant1LogitBiasLeftBuilder {
    extensions: Extensions<OpenValue<FiniteNumber>>,
}
impl GatewayInferenceInputCreatePromptRenderRequestVariant1LogitBiasLeftBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: OpenValue<FiniteNumber>) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceInputCreatePromptRenderRequestVariant1LogitBiasLeft> {
        Ok(
            GatewayInferenceInputCreatePromptRenderRequestVariant1LogitBiasLeft {
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputCreatePromptRenderRequestVariant1LogitBiasLeft> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCreatePromptRenderRequestVariant1LogitBiasLeft::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptRenderRequestVariant1LogitBiasLeftBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreatePromptRenderRequestVariant1LogitBiasLeftBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptRenderRequestVariant1LogitBiasLeft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceInputCreatePromptRenderRequestVariant1LogitBiasLeft([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s002733`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreatePromptRenderRequestVariant1Model {
    Variant1(String),
    Variant2(GatewayInferenceInputCreatePromptRenderRequestVariant1ModelVariant2),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputCreatePromptRenderRequestVariant1Model {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreatePromptRenderRequestVariant1Model([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002735`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreatePromptRenderRequestVariant1ModelVariant2 {
    Gpt5,
    Gpt5Mini,
    Gpt5Nano,
    O4Mini,
    O3,
    O3Mini,
    O1,
    O1Mini,
    Gpt4o,
    Gpt4oMini,
    Gpt4o20240513,
    Gpt4Turbo,
    Gpt4Turbo20240409,
    Gpt40125Preview,
    Gpt4TurboPreview,
    Gpt41106Preview,
    Gpt4VisionPreview,
    Gpt4,
    Gpt40314,
    Gpt40613,
    Gpt432k,
    Gpt432k0314,
    Gpt432k0613,
    Gpt35Turbo,
    Gpt35Turbo16k,
    Gpt35Turbo0301,
    Gpt35Turbo0613,
    Gpt35Turbo1106,
    Gpt35Turbo0125,
    Gpt35Turbo16k0613,
    Unknown(String),
}
impl GatewayInferenceInputCreatePromptRenderRequestVariant1ModelVariant2 {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Gpt5 => "gpt-5",
            Self::Gpt5Mini => "gpt-5-mini",
            Self::Gpt5Nano => "gpt-5-nano",
            Self::O4Mini => "o4-mini",
            Self::O3 => "o3",
            Self::O3Mini => "o3-mini",
            Self::O1 => "o1",
            Self::O1Mini => "o1-mini",
            Self::Gpt4o => "gpt-4o",
            Self::Gpt4oMini => "gpt-4o-mini",
            Self::Gpt4o20240513 => "gpt-4o-2024-05-13",
            Self::Gpt4Turbo => "gpt-4-turbo",
            Self::Gpt4Turbo20240409 => "gpt-4-turbo-2024-04-09",
            Self::Gpt40125Preview => "gpt-4-0125-preview",
            Self::Gpt4TurboPreview => "gpt-4-turbo-preview",
            Self::Gpt41106Preview => "gpt-4-1106-preview",
            Self::Gpt4VisionPreview => "gpt-4-vision-preview",
            Self::Gpt4 => "gpt-4",
            Self::Gpt40314 => "gpt-4-0314",
            Self::Gpt40613 => "gpt-4-0613",
            Self::Gpt432k => "gpt-4-32k",
            Self::Gpt432k0314 => "gpt-4-32k-0314",
            Self::Gpt432k0613 => "gpt-4-32k-0613",
            Self::Gpt35Turbo => "gpt-3.5-turbo",
            Self::Gpt35Turbo16k => "gpt-3.5-turbo-16k",
            Self::Gpt35Turbo0301 => "gpt-3.5-turbo-0301",
            Self::Gpt35Turbo0613 => "gpt-3.5-turbo-0613",
            Self::Gpt35Turbo1106 => "gpt-3.5-turbo-1106",
            Self::Gpt35Turbo0125 => "gpt-3.5-turbo-0125",
            Self::Gpt35Turbo16k0613 => "gpt-3.5-turbo-16k-0613",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputCreatePromptRenderRequestVariant1ModelVariant2 {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputCreatePromptRenderRequestVariant1ModelVariant2 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "gpt-5" => Self::Gpt5,
            "gpt-5-mini" => Self::Gpt5Mini,
            "gpt-5-nano" => Self::Gpt5Nano,
            "o4-mini" => Self::O4Mini,
            "o3" => Self::O3,
            "o3-mini" => Self::O3Mini,
            "o1" => Self::O1,
            "o1-mini" => Self::O1Mini,
            "gpt-4o" => Self::Gpt4o,
            "gpt-4o-mini" => Self::Gpt4oMini,
            "gpt-4o-2024-05-13" => Self::Gpt4o20240513,
            "gpt-4-turbo" => Self::Gpt4Turbo,
            "gpt-4-turbo-2024-04-09" => Self::Gpt4Turbo20240409,
            "gpt-4-0125-preview" => Self::Gpt40125Preview,
            "gpt-4-turbo-preview" => Self::Gpt4TurboPreview,
            "gpt-4-1106-preview" => Self::Gpt41106Preview,
            "gpt-4-vision-preview" => Self::Gpt4VisionPreview,
            "gpt-4" => Self::Gpt4,
            "gpt-4-0314" => Self::Gpt40314,
            "gpt-4-0613" => Self::Gpt40613,
            "gpt-4-32k" => Self::Gpt432k,
            "gpt-4-32k-0314" => Self::Gpt432k0314,
            "gpt-4-32k-0613" => Self::Gpt432k0613,
            "gpt-3.5-turbo" => Self::Gpt35Turbo,
            "gpt-3.5-turbo-16k" => Self::Gpt35Turbo16k,
            "gpt-3.5-turbo-0301" => Self::Gpt35Turbo0301,
            "gpt-3.5-turbo-0613" => Self::Gpt35Turbo0613,
            "gpt-3.5-turbo-1106" => Self::Gpt35Turbo1106,
            "gpt-3.5-turbo-0125" => Self::Gpt35Turbo0125,
            "gpt-3.5-turbo-16k-0613" => Self::Gpt35Turbo16k0613,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptRenderRequestVariant1ModelVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceInputCreatePromptRenderRequestVariant1ModelVariant2([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s002793`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreatePromptRenderRequestVariant1ResponseFormat {
    Variant1(GatewayInferenceInputResponseFormatText),
    Variant2(GatewayInferenceInputResponseFormatJsonSchema),
    Variant3(GatewayInferenceInputResponseFormatJsonObject),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputCreatePromptRenderRequestVariant1ResponseFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceInputCreatePromptRenderRequestVariant1ResponseFormat([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s002798`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreatePromptRenderRequestVariant1Stop {
    Variant1(Nullable<String>),
    Variant2(Vec<String>),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputCreatePromptRenderRequestVariant1Stop {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreatePromptRenderRequestVariant1Stop([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002809`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCreatePromptRenderRequestVariant1Thinking {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputCreatePromptRenderRequestVariant1ThinkingType,
    #[serde(rename = "budget_tokens", default)]
    pub budget_tokens: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputCreatePromptRenderRequestVariant1Thinking {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "budget_tokens"];
        if self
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
        if !self.budget_tokens.is_unset() {
            map.serialize_entry("budget_tokens", &self.budget_tokens)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputCreatePromptRenderRequestVariant1Thinking {
    pub fn builder() -> GatewayInferenceInputCreatePromptRenderRequestVariant1ThinkingBuilder {
        GatewayInferenceInputCreatePromptRenderRequestVariant1ThinkingBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002809";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCreatePromptRenderRequestVariant1ThinkingBuilder {
    r#type: Option<GatewayInferenceInputCreatePromptRenderRequestVariant1ThinkingType>,
    budget_tokens: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputCreatePromptRenderRequestVariant1ThinkingBuilder {
    pub fn r#type(
        mut self,
        value: GatewayInferenceInputCreatePromptRenderRequestVariant1ThinkingType,
    ) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn budget_tokens(mut self, value: Optional<FiniteNumber>) -> Self {
        self.budget_tokens = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceInputCreatePromptRenderRequestVariant1Thinking> {
        Ok(
            GatewayInferenceInputCreatePromptRenderRequestVariant1Thinking {
                r#type: self
                    .r#type
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                budget_tokens: self.budget_tokens,
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputCreatePromptRenderRequestVariant1Thinking> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCreatePromptRenderRequestVariant1Thinking::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptRenderRequestVariant1ThinkingBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceInputCreatePromptRenderRequestVariant1ThinkingBuilder([REDACTED])",
        )
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptRenderRequestVariant1Thinking {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreatePromptRenderRequestVariant1Thinking([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002811`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreatePromptRenderRequestVariant1ThinkingType {
    Enabled,
    Disabled,
    Unknown(String),
}
impl GatewayInferenceInputCreatePromptRenderRequestVariant1ThinkingType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Enabled => "enabled",
            Self::Disabled => "disabled",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputCreatePromptRenderRequestVariant1ThinkingType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputCreatePromptRenderRequestVariant1ThinkingType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "enabled" => Self::Enabled,
            "disabled" => Self::Disabled,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptRenderRequestVariant1ThinkingType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceInputCreatePromptRenderRequestVariant1ThinkingType([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s002835`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceInputCreatePromptRenderRequestVariant1Variables(
    Intersection<
        GatewayInferenceInputCreatePromptRenderRequestVariant1VariablesLeft,
        GatewayJsonObject,
    >,
);
impl GatewayInferenceInputCreatePromptRenderRequestVariant1Variables {
    pub fn new(
        left: GatewayInferenceInputCreatePromptRenderRequestVariant1VariablesLeft,
        right: GatewayJsonObject,
    ) -> crate::Result<Self> {
        Intersection::new(left, right).map(Self)
    }
    pub fn left(&self) -> &GatewayInferenceInputCreatePromptRenderRequestVariant1VariablesLeft {
        self.0.left()
    }
    pub fn right(&self) -> &GatewayJsonObject {
        self.0.right()
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptRenderRequestVariant1Variables {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreatePromptRenderRequestVariant1Variables([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002836`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCreatePromptRenderRequestVariant1VariablesLeft {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputCreatePromptRenderRequestVariant1VariablesLeft {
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
impl GatewayInferenceInputCreatePromptRenderRequestVariant1VariablesLeft {
    pub fn builder() -> GatewayInferenceInputCreatePromptRenderRequestVariant1VariablesLeftBuilder {
        GatewayInferenceInputCreatePromptRenderRequestVariant1VariablesLeftBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002836";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCreatePromptRenderRequestVariant1VariablesLeftBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputCreatePromptRenderRequestVariant1VariablesLeftBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceInputCreatePromptRenderRequestVariant1VariablesLeft> {
        Ok(
            GatewayInferenceInputCreatePromptRenderRequestVariant1VariablesLeft {
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputCreatePromptRenderRequestVariant1VariablesLeft> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCreatePromptRenderRequestVariant1VariablesLeft::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptRenderRequestVariant1VariablesLeftBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreatePromptRenderRequestVariant1VariablesLeftBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptRenderRequestVariant1VariablesLeft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceInputCreatePromptRenderRequestVariant1VariablesLeft([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s002837`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCreatePromptRenderRequestVariant2 {
    #[serde(rename = "model", default)]
    pub model: Optional<GatewayInferenceInputCreatePromptRenderRequestVariant2Model>,
    #[serde(rename = "prompt", default)]
    pub prompt: Patch<GatewayInferenceInputCreatePromptRenderRequestVariant2Prompt>,
    #[serde(rename = "best_of", default)]
    pub best_of: Patch<FiniteNumber>,
    #[serde(rename = "echo", default)]
    pub echo: Patch<bool>,
    #[serde(rename = "frequency_penalty", default)]
    pub frequency_penalty: Patch<FiniteNumber>,
    #[serde(rename = "logit_bias", default)]
    pub logit_bias: Patch<GatewayInferenceInputCreatePromptRenderRequestVariant2LogitBias>,
    #[serde(rename = "logprobs", default)]
    pub logprobs: Patch<FiniteNumber>,
    #[serde(rename = "max_tokens", default)]
    pub max_tokens: Patch<FiniteNumber>,
    #[serde(rename = "n", default)]
    pub n: Patch<FiniteNumber>,
    #[serde(rename = "presence_penalty", default)]
    pub presence_penalty: Patch<FiniteNumber>,
    #[serde(rename = "seed", default)]
    pub seed: Patch<FiniteNumber>,
    #[serde(rename = "stop", default)]
    pub stop: Patch<GatewayInferenceInputCreatePromptRenderRequestVariant2Stop>,
    #[serde(rename = "stream", default)]
    pub stream: Patch<bool>,
    #[serde(rename = "stream_options", default)]
    pub stream_options: Patch<GatewayInferenceInputChatCompletionStreamOptions>,
    #[serde(rename = "suffix", default)]
    pub suffix: Patch<String>,
    #[serde(rename = "temperature", default)]
    pub temperature: Patch<FiniteNumber>,
    #[serde(rename = "top_p", default)]
    pub top_p: Patch<FiniteNumber>,
    #[serde(rename = "user", default)]
    pub user: Optional<String>,
    #[serde(rename = "variables")]
    pub variables: GatewayInferenceInputCreatePromptRenderRequestVariant2Variables,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputCreatePromptRenderRequestVariant2 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "model",
            "prompt",
            "best_of",
            "echo",
            "frequency_penalty",
            "logit_bias",
            "logprobs",
            "max_tokens",
            "n",
            "presence_penalty",
            "seed",
            "stop",
            "stream",
            "stream_options",
            "suffix",
            "temperature",
            "top_p",
            "user",
            "variables",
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
        if !self.model.is_unset() {
            map.serialize_entry("model", &self.model)?;
        }
        if !self.prompt.is_unset() {
            map.serialize_entry("prompt", &self.prompt)?;
        }
        if !self.best_of.is_unset() {
            map.serialize_entry("best_of", &self.best_of)?;
        }
        if !self.echo.is_unset() {
            map.serialize_entry("echo", &self.echo)?;
        }
        if !self.frequency_penalty.is_unset() {
            map.serialize_entry("frequency_penalty", &self.frequency_penalty)?;
        }
        if !self.logit_bias.is_unset() {
            map.serialize_entry("logit_bias", &self.logit_bias)?;
        }
        if !self.logprobs.is_unset() {
            map.serialize_entry("logprobs", &self.logprobs)?;
        }
        if !self.max_tokens.is_unset() {
            map.serialize_entry("max_tokens", &self.max_tokens)?;
        }
        if !self.n.is_unset() {
            map.serialize_entry("n", &self.n)?;
        }
        if !self.presence_penalty.is_unset() {
            map.serialize_entry("presence_penalty", &self.presence_penalty)?;
        }
        if !self.seed.is_unset() {
            map.serialize_entry("seed", &self.seed)?;
        }
        if !self.stop.is_unset() {
            map.serialize_entry("stop", &self.stop)?;
        }
        if !self.stream.is_unset() {
            map.serialize_entry("stream", &self.stream)?;
        }
        if !self.stream_options.is_unset() {
            map.serialize_entry("stream_options", &self.stream_options)?;
        }
        if !self.suffix.is_unset() {
            map.serialize_entry("suffix", &self.suffix)?;
        }
        if !self.temperature.is_unset() {
            map.serialize_entry("temperature", &self.temperature)?;
        }
        if !self.top_p.is_unset() {
            map.serialize_entry("top_p", &self.top_p)?;
        }
        if !self.user.is_unset() {
            map.serialize_entry("user", &self.user)?;
        }
        map.serialize_entry("variables", &self.variables)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputCreatePromptRenderRequestVariant2 {
    pub fn builder() -> GatewayInferenceInputCreatePromptRenderRequestVariant2Builder {
        GatewayInferenceInputCreatePromptRenderRequestVariant2Builder::default()
    }
    pub const SCHEMA: &'static str = "s002837";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCreatePromptRenderRequestVariant2Builder {
    model: Optional<GatewayInferenceInputCreatePromptRenderRequestVariant2Model>,
    prompt: Patch<GatewayInferenceInputCreatePromptRenderRequestVariant2Prompt>,
    best_of: Patch<FiniteNumber>,
    echo: Patch<bool>,
    frequency_penalty: Patch<FiniteNumber>,
    logit_bias: Patch<GatewayInferenceInputCreatePromptRenderRequestVariant2LogitBias>,
    logprobs: Patch<FiniteNumber>,
    max_tokens: Patch<FiniteNumber>,
    n: Patch<FiniteNumber>,
    presence_penalty: Patch<FiniteNumber>,
    seed: Patch<FiniteNumber>,
    stop: Patch<GatewayInferenceInputCreatePromptRenderRequestVariant2Stop>,
    stream: Patch<bool>,
    stream_options: Patch<GatewayInferenceInputChatCompletionStreamOptions>,
    suffix: Patch<String>,
    temperature: Patch<FiniteNumber>,
    top_p: Patch<FiniteNumber>,
    user: Optional<String>,
    variables: Option<GatewayInferenceInputCreatePromptRenderRequestVariant2Variables>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputCreatePromptRenderRequestVariant2Builder {
    pub fn model(
        mut self,
        value: Optional<GatewayInferenceInputCreatePromptRenderRequestVariant2Model>,
    ) -> Self {
        self.model = value;
        self
    }
    pub fn prompt(
        mut self,
        value: Patch<GatewayInferenceInputCreatePromptRenderRequestVariant2Prompt>,
    ) -> Self {
        self.prompt = value;
        self
    }
    pub fn best_of(mut self, value: Patch<FiniteNumber>) -> Self {
        self.best_of = value;
        self
    }
    pub fn echo(mut self, value: Patch<bool>) -> Self {
        self.echo = value;
        self
    }
    pub fn frequency_penalty(mut self, value: Patch<FiniteNumber>) -> Self {
        self.frequency_penalty = value;
        self
    }
    pub fn logit_bias(
        mut self,
        value: Patch<GatewayInferenceInputCreatePromptRenderRequestVariant2LogitBias>,
    ) -> Self {
        self.logit_bias = value;
        self
    }
    pub fn logprobs(mut self, value: Patch<FiniteNumber>) -> Self {
        self.logprobs = value;
        self
    }
    pub fn max_tokens(mut self, value: Patch<FiniteNumber>) -> Self {
        self.max_tokens = value;
        self
    }
    pub fn n(mut self, value: Patch<FiniteNumber>) -> Self {
        self.n = value;
        self
    }
    pub fn presence_penalty(mut self, value: Patch<FiniteNumber>) -> Self {
        self.presence_penalty = value;
        self
    }
    pub fn seed(mut self, value: Patch<FiniteNumber>) -> Self {
        self.seed = value;
        self
    }
    pub fn stop(
        mut self,
        value: Patch<GatewayInferenceInputCreatePromptRenderRequestVariant2Stop>,
    ) -> Self {
        self.stop = value;
        self
    }
    pub fn stream(mut self, value: Patch<bool>) -> Self {
        self.stream = value;
        self
    }
    pub fn stream_options(
        mut self,
        value: Patch<GatewayInferenceInputChatCompletionStreamOptions>,
    ) -> Self {
        self.stream_options = value;
        self
    }
    pub fn suffix(mut self, value: Patch<String>) -> Self {
        self.suffix = value;
        self
    }
    pub fn temperature(mut self, value: Patch<FiniteNumber>) -> Self {
        self.temperature = value;
        self
    }
    pub fn top_p(mut self, value: Patch<FiniteNumber>) -> Self {
        self.top_p = value;
        self
    }
    pub fn user(mut self, value: Optional<String>) -> Self {
        self.user = value;
        self
    }
    pub fn variables(
        mut self,
        value: GatewayInferenceInputCreatePromptRenderRequestVariant2Variables,
    ) -> Self {
        self.variables = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputCreatePromptRenderRequestVariant2> {
        Ok(GatewayInferenceInputCreatePromptRenderRequestVariant2 {
            model: self.model,
            prompt: self.prompt,
            best_of: self.best_of,
            echo: self.echo,
            frequency_penalty: self.frequency_penalty,
            logit_bias: self.logit_bias,
            logprobs: self.logprobs,
            max_tokens: self.max_tokens,
            n: self.n,
            presence_penalty: self.presence_penalty,
            seed: self.seed,
            stop: self.stop,
            stream: self.stream,
            stream_options: self.stream_options,
            suffix: self.suffix,
            temperature: self.temperature,
            top_p: self.top_p,
            user: self.user,
            variables: self
                .variables
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputCreatePromptRenderRequestVariant2> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCreatePromptRenderRequestVariant2::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptRenderRequestVariant2Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreatePromptRenderRequestVariant2Builder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptRenderRequestVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreatePromptRenderRequestVariant2([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002868`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceInputCreatePromptRenderRequestVariant2LogitBias(
    Intersection<
        GatewayInferenceInputCreatePromptRenderRequestVariant2LogitBiasLeft,
        GatewayJsonObject,
    >,
);
impl GatewayInferenceInputCreatePromptRenderRequestVariant2LogitBias {
    pub fn new(
        left: GatewayInferenceInputCreatePromptRenderRequestVariant2LogitBiasLeft,
        right: GatewayJsonObject,
    ) -> crate::Result<Self> {
        Intersection::new(left, right).map(Self)
    }
    pub fn left(&self) -> &GatewayInferenceInputCreatePromptRenderRequestVariant2LogitBiasLeft {
        self.0.left()
    }
    pub fn right(&self) -> &GatewayJsonObject {
        self.0.right()
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptRenderRequestVariant2LogitBias {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreatePromptRenderRequestVariant2LogitBias([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002869`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCreatePromptRenderRequestVariant2LogitBiasLeft {
    #[serde(flatten)]
    pub extensions: Extensions<OpenValue<FiniteNumber>>,
}
impl Serialize for GatewayInferenceInputCreatePromptRenderRequestVariant2LogitBiasLeft {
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
impl GatewayInferenceInputCreatePromptRenderRequestVariant2LogitBiasLeft {
    pub fn builder() -> GatewayInferenceInputCreatePromptRenderRequestVariant2LogitBiasLeftBuilder {
        GatewayInferenceInputCreatePromptRenderRequestVariant2LogitBiasLeftBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002869";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCreatePromptRenderRequestVariant2LogitBiasLeftBuilder {
    extensions: Extensions<OpenValue<FiniteNumber>>,
}
impl GatewayInferenceInputCreatePromptRenderRequestVariant2LogitBiasLeftBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: OpenValue<FiniteNumber>) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceInputCreatePromptRenderRequestVariant2LogitBiasLeft> {
        Ok(
            GatewayInferenceInputCreatePromptRenderRequestVariant2LogitBiasLeft {
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputCreatePromptRenderRequestVariant2LogitBiasLeft> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCreatePromptRenderRequestVariant2LogitBiasLeft::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptRenderRequestVariant2LogitBiasLeftBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreatePromptRenderRequestVariant2LogitBiasLeftBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptRenderRequestVariant2LogitBiasLeft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceInputCreatePromptRenderRequestVariant2LogitBiasLeft([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s002840`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreatePromptRenderRequestVariant2Model {
    Variant1(String),
    Variant2(GatewayInferenceInputCreatePromptRenderRequestVariant2ModelVariant2),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputCreatePromptRenderRequestVariant2Model {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreatePromptRenderRequestVariant2Model([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002842`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreatePromptRenderRequestVariant2ModelVariant2 {
    Gpt35TurboInstruct,
    Davinci002,
    Babbage002,
    Unknown(String),
}
impl GatewayInferenceInputCreatePromptRenderRequestVariant2ModelVariant2 {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Gpt35TurboInstruct => "gpt-3.5-turbo-instruct",
            Self::Davinci002 => "davinci-002",
            Self::Babbage002 => "babbage-002",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputCreatePromptRenderRequestVariant2ModelVariant2 {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputCreatePromptRenderRequestVariant2ModelVariant2 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "gpt-3.5-turbo-instruct" => Self::Gpt35TurboInstruct,
            "davinci-002" => Self::Davinci002,
            "babbage-002" => Self::Babbage002,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptRenderRequestVariant2ModelVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceInputCreatePromptRenderRequestVariant2ModelVariant2([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s002848`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreatePromptRenderRequestVariant2Prompt {
    Variant1(String),
    Variant2(Vec<String>),
    Variant3(Vec<FiniteNumber>),
    Variant4(Vec<Vec<FiniteNumber>>),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputCreatePromptRenderRequestVariant2Prompt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreatePromptRenderRequestVariant2Prompt([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002888`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreatePromptRenderRequestVariant2Stop {
    Variant1(Nullable<String>),
    Variant2(Vec<String>),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputCreatePromptRenderRequestVariant2Stop {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreatePromptRenderRequestVariant2Stop([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002908`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceInputCreatePromptRenderRequestVariant2Variables(
    Intersection<
        GatewayInferenceInputCreatePromptRenderRequestVariant2VariablesLeft,
        GatewayJsonObject,
    >,
);
impl GatewayInferenceInputCreatePromptRenderRequestVariant2Variables {
    pub fn new(
        left: GatewayInferenceInputCreatePromptRenderRequestVariant2VariablesLeft,
        right: GatewayJsonObject,
    ) -> crate::Result<Self> {
        Intersection::new(left, right).map(Self)
    }
    pub fn left(&self) -> &GatewayInferenceInputCreatePromptRenderRequestVariant2VariablesLeft {
        self.0.left()
    }
    pub fn right(&self) -> &GatewayJsonObject {
        self.0.right()
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptRenderRequestVariant2Variables {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreatePromptRenderRequestVariant2Variables([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002909`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCreatePromptRenderRequestVariant2VariablesLeft {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputCreatePromptRenderRequestVariant2VariablesLeft {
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
impl GatewayInferenceInputCreatePromptRenderRequestVariant2VariablesLeft {
    pub fn builder() -> GatewayInferenceInputCreatePromptRenderRequestVariant2VariablesLeftBuilder {
        GatewayInferenceInputCreatePromptRenderRequestVariant2VariablesLeftBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002909";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCreatePromptRenderRequestVariant2VariablesLeftBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputCreatePromptRenderRequestVariant2VariablesLeftBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceInputCreatePromptRenderRequestVariant2VariablesLeft> {
        Ok(
            GatewayInferenceInputCreatePromptRenderRequestVariant2VariablesLeft {
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputCreatePromptRenderRequestVariant2VariablesLeft> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCreatePromptRenderRequestVariant2VariablesLeft::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptRenderRequestVariant2VariablesLeftBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreatePromptRenderRequestVariant2VariablesLeftBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCreatePromptRenderRequestVariant2VariablesLeft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceInputCreatePromptRenderRequestVariant2VariablesLeft([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s004646`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCreateRerankRequest {
    #[serde(rename = "model")]
    pub model: String,
    #[serde(rename = "query")]
    pub query: String,
    #[serde(rename = "documents")]
    pub documents: Vec<GatewayInferenceInputRerankDocument>,
    #[serde(rename = "top_n", default)]
    pub top_n: Optional<FiniteNumber>,
    #[serde(rename = "return_documents", default)]
    pub return_documents: Optional<bool>,
    #[serde(rename = "max_tokens_per_doc", default)]
    pub max_tokens_per_doc: Optional<FiniteNumber>,
    #[serde(rename = "priority", default)]
    pub priority: Optional<FiniteNumber>,
    #[serde(rename = "rank_fields", default)]
    pub rank_fields: Optional<Vec<String>>,
    #[serde(rename = "truncation", default)]
    pub truncation: Optional<bool>,
    #[serde(rename = "parameters", default)]
    pub parameters: Optional<GatewayInferenceInputCreateRerankRequestParameters>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputCreateRerankRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "model",
            "query",
            "documents",
            "top_n",
            "return_documents",
            "max_tokens_per_doc",
            "priority",
            "rank_fields",
            "truncation",
            "parameters",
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
        map.serialize_entry("model", &self.model)?;
        map.serialize_entry("query", &self.query)?;
        map.serialize_entry("documents", &self.documents)?;
        if !self.top_n.is_unset() {
            map.serialize_entry("top_n", &self.top_n)?;
        }
        if !self.return_documents.is_unset() {
            map.serialize_entry("return_documents", &self.return_documents)?;
        }
        if !self.max_tokens_per_doc.is_unset() {
            map.serialize_entry("max_tokens_per_doc", &self.max_tokens_per_doc)?;
        }
        if !self.priority.is_unset() {
            map.serialize_entry("priority", &self.priority)?;
        }
        if !self.rank_fields.is_unset() {
            map.serialize_entry("rank_fields", &self.rank_fields)?;
        }
        if !self.truncation.is_unset() {
            map.serialize_entry("truncation", &self.truncation)?;
        }
        if !self.parameters.is_unset() {
            map.serialize_entry("parameters", &self.parameters)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputCreateRerankRequest {
    pub fn builder() -> GatewayInferenceInputCreateRerankRequestBuilder {
        GatewayInferenceInputCreateRerankRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004646";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCreateRerankRequestBuilder {
    model: Option<String>,
    query: Option<String>,
    documents: Option<Vec<GatewayInferenceInputRerankDocument>>,
    top_n: Optional<FiniteNumber>,
    return_documents: Optional<bool>,
    max_tokens_per_doc: Optional<FiniteNumber>,
    priority: Optional<FiniteNumber>,
    rank_fields: Optional<Vec<String>>,
    truncation: Optional<bool>,
    parameters: Optional<GatewayInferenceInputCreateRerankRequestParameters>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputCreateRerankRequestBuilder {
    pub fn model(mut self, value: String) -> Self {
        self.model = Some(value);
        self
    }
    pub fn query(mut self, value: String) -> Self {
        self.query = Some(value);
        self
    }
    pub fn documents(mut self, value: Vec<GatewayInferenceInputRerankDocument>) -> Self {
        self.documents = Some(value);
        self
    }
    pub fn top_n(mut self, value: Optional<FiniteNumber>) -> Self {
        self.top_n = value;
        self
    }
    pub fn return_documents(mut self, value: Optional<bool>) -> Self {
        self.return_documents = value;
        self
    }
    pub fn max_tokens_per_doc(mut self, value: Optional<FiniteNumber>) -> Self {
        self.max_tokens_per_doc = value;
        self
    }
    pub fn priority(mut self, value: Optional<FiniteNumber>) -> Self {
        self.priority = value;
        self
    }
    pub fn rank_fields(mut self, value: Optional<Vec<String>>) -> Self {
        self.rank_fields = value;
        self
    }
    pub fn truncation(mut self, value: Optional<bool>) -> Self {
        self.truncation = value;
        self
    }
    pub fn parameters(
        mut self,
        value: Optional<GatewayInferenceInputCreateRerankRequestParameters>,
    ) -> Self {
        self.parameters = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputCreateRerankRequest> {
        Ok(GatewayInferenceInputCreateRerankRequest {
            model: self
                .model
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            query: self
                .query
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            documents: self
                .documents
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            top_n: self.top_n,
            return_documents: self.return_documents,
            max_tokens_per_doc: self.max_tokens_per_doc,
            priority: self.priority,
            rank_fields: self.rank_fields,
            truncation: self.truncation,
            parameters: self.parameters,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputCreateRerankRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCreateRerankRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCreateRerankRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateRerankRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCreateRerankRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateRerankRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004672`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceInputCreateRerankRequestParameters(
    Intersection<GatewayInferenceInputCreateRerankRequestParametersLeft, GatewayJsonObject>,
);
impl GatewayInferenceInputCreateRerankRequestParameters {
    pub fn new(
        left: GatewayInferenceInputCreateRerankRequestParametersLeft,
        right: GatewayJsonObject,
    ) -> crate::Result<Self> {
        Intersection::new(left, right).map(Self)
    }
    pub fn left(&self) -> &GatewayInferenceInputCreateRerankRequestParametersLeft {
        self.0.left()
    }
    pub fn right(&self) -> &GatewayJsonObject {
        self.0.right()
    }
}
impl fmt::Debug for GatewayInferenceInputCreateRerankRequestParameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateRerankRequestParameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004673`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCreateRerankRequestParametersLeft {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputCreateRerankRequestParametersLeft {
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
impl GatewayInferenceInputCreateRerankRequestParametersLeft {
    pub fn builder() -> GatewayInferenceInputCreateRerankRequestParametersLeftBuilder {
        GatewayInferenceInputCreateRerankRequestParametersLeftBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004673";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCreateRerankRequestParametersLeftBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputCreateRerankRequestParametersLeftBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputCreateRerankRequestParametersLeft> {
        Ok(GatewayInferenceInputCreateRerankRequestParametersLeft {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputCreateRerankRequestParametersLeft> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCreateRerankRequestParametersLeft::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCreateRerankRequestParametersLeftBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateRerankRequestParametersLeftBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCreateRerankRequestParametersLeft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateRerankRequestParametersLeft([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003382`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCreateResponse {
    #[serde(rename = "metadata", default)]
    pub metadata: Patch<GatewayInferenceInputMetadata>,
    #[serde(rename = "temperature", default)]
    pub temperature: Patch<FiniteNumber>,
    #[serde(rename = "top_p", default)]
    pub top_p: Patch<FiniteNumber>,
    #[serde(rename = "user", default)]
    pub user: Optional<String>,
    #[serde(rename = "previous_response_id", default)]
    pub previous_response_id: Patch<String>,
    #[serde(rename = "model")]
    pub model: GatewayInferenceInputModelIdsResponses,
    #[serde(rename = "reasoning", default)]
    pub reasoning: Patch<GatewayInferenceInputReasoning>,
    #[serde(rename = "max_output_tokens", default)]
    pub max_output_tokens: Patch<FiniteNumber>,
    #[serde(rename = "instructions", default)]
    pub instructions: Patch<String>,
    #[serde(rename = "text", default)]
    pub text: Optional<GatewayInferenceInputCreateResponseText>,
    #[serde(rename = "tools", default)]
    pub tools: Optional<Vec<GatewayInferenceInputTool>>,
    #[serde(rename = "tool_choice", default)]
    pub tool_choice: Optional<GatewayInferenceInputCreateResponseToolChoice>,
    #[serde(rename = "truncation", default)]
    pub truncation: Patch<GatewayInferenceInputCreateResponseTruncation>,
    #[serde(rename = "input")]
    pub input: GatewayInferenceInputCreateResponseInput,
    #[serde(rename = "include", default)]
    pub include: Patch<Vec<GatewayInferenceInputIncludable>>,
    #[serde(rename = "parallel_tool_calls", default)]
    pub parallel_tool_calls: Patch<bool>,
    #[serde(rename = "store", default)]
    pub store: Patch<bool>,
    #[serde(rename = "stream", default)]
    pub stream: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputCreateResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "metadata",
            "temperature",
            "top_p",
            "user",
            "previous_response_id",
            "model",
            "reasoning",
            "max_output_tokens",
            "instructions",
            "text",
            "tools",
            "tool_choice",
            "truncation",
            "input",
            "include",
            "parallel_tool_calls",
            "store",
            "stream",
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
        if !self.metadata.is_unset() {
            map.serialize_entry("metadata", &self.metadata)?;
        }
        if !self.temperature.is_unset() {
            map.serialize_entry("temperature", &self.temperature)?;
        }
        if !self.top_p.is_unset() {
            map.serialize_entry("top_p", &self.top_p)?;
        }
        if !self.user.is_unset() {
            map.serialize_entry("user", &self.user)?;
        }
        if !self.previous_response_id.is_unset() {
            map.serialize_entry("previous_response_id", &self.previous_response_id)?;
        }
        map.serialize_entry("model", &self.model)?;
        if !self.reasoning.is_unset() {
            map.serialize_entry("reasoning", &self.reasoning)?;
        }
        if !self.max_output_tokens.is_unset() {
            map.serialize_entry("max_output_tokens", &self.max_output_tokens)?;
        }
        if !self.instructions.is_unset() {
            map.serialize_entry("instructions", &self.instructions)?;
        }
        if !self.text.is_unset() {
            map.serialize_entry("text", &self.text)?;
        }
        if !self.tools.is_unset() {
            map.serialize_entry("tools", &self.tools)?;
        }
        if !self.tool_choice.is_unset() {
            map.serialize_entry("tool_choice", &self.tool_choice)?;
        }
        if !self.truncation.is_unset() {
            map.serialize_entry("truncation", &self.truncation)?;
        }
        map.serialize_entry("input", &self.input)?;
        if !self.include.is_unset() {
            map.serialize_entry("include", &self.include)?;
        }
        if !self.parallel_tool_calls.is_unset() {
            map.serialize_entry("parallel_tool_calls", &self.parallel_tool_calls)?;
        }
        if !self.store.is_unset() {
            map.serialize_entry("store", &self.store)?;
        }
        if !self.stream.is_unset() {
            map.serialize_entry("stream", &self.stream)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputCreateResponse {
    pub fn builder() -> GatewayInferenceInputCreateResponseBuilder {
        GatewayInferenceInputCreateResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003382";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCreateResponseBuilder {
    metadata: Patch<GatewayInferenceInputMetadata>,
    temperature: Patch<FiniteNumber>,
    top_p: Patch<FiniteNumber>,
    user: Optional<String>,
    previous_response_id: Patch<String>,
    model: Option<GatewayInferenceInputModelIdsResponses>,
    reasoning: Patch<GatewayInferenceInputReasoning>,
    max_output_tokens: Patch<FiniteNumber>,
    instructions: Patch<String>,
    text: Optional<GatewayInferenceInputCreateResponseText>,
    tools: Optional<Vec<GatewayInferenceInputTool>>,
    tool_choice: Optional<GatewayInferenceInputCreateResponseToolChoice>,
    truncation: Patch<GatewayInferenceInputCreateResponseTruncation>,
    input: Option<GatewayInferenceInputCreateResponseInput>,
    include: Patch<Vec<GatewayInferenceInputIncludable>>,
    parallel_tool_calls: Patch<bool>,
    store: Patch<bool>,
    stream: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputCreateResponseBuilder {
    pub fn metadata(mut self, value: Patch<GatewayInferenceInputMetadata>) -> Self {
        self.metadata = value;
        self
    }
    pub fn temperature(mut self, value: Patch<FiniteNumber>) -> Self {
        self.temperature = value;
        self
    }
    pub fn top_p(mut self, value: Patch<FiniteNumber>) -> Self {
        self.top_p = value;
        self
    }
    pub fn user(mut self, value: Optional<String>) -> Self {
        self.user = value;
        self
    }
    pub fn previous_response_id(mut self, value: Patch<String>) -> Self {
        self.previous_response_id = value;
        self
    }
    pub fn model(mut self, value: GatewayInferenceInputModelIdsResponses) -> Self {
        self.model = Some(value);
        self
    }
    pub fn reasoning(mut self, value: Patch<GatewayInferenceInputReasoning>) -> Self {
        self.reasoning = value;
        self
    }
    pub fn max_output_tokens(mut self, value: Patch<FiniteNumber>) -> Self {
        self.max_output_tokens = value;
        self
    }
    pub fn instructions(mut self, value: Patch<String>) -> Self {
        self.instructions = value;
        self
    }
    pub fn text(mut self, value: Optional<GatewayInferenceInputCreateResponseText>) -> Self {
        self.text = value;
        self
    }
    pub fn tools(mut self, value: Optional<Vec<GatewayInferenceInputTool>>) -> Self {
        self.tools = value;
        self
    }
    pub fn tool_choice(
        mut self,
        value: Optional<GatewayInferenceInputCreateResponseToolChoice>,
    ) -> Self {
        self.tool_choice = value;
        self
    }
    pub fn truncation(
        mut self,
        value: Patch<GatewayInferenceInputCreateResponseTruncation>,
    ) -> Self {
        self.truncation = value;
        self
    }
    pub fn input(mut self, value: GatewayInferenceInputCreateResponseInput) -> Self {
        self.input = Some(value);
        self
    }
    pub fn include(mut self, value: Patch<Vec<GatewayInferenceInputIncludable>>) -> Self {
        self.include = value;
        self
    }
    pub fn parallel_tool_calls(mut self, value: Patch<bool>) -> Self {
        self.parallel_tool_calls = value;
        self
    }
    pub fn store(mut self, value: Patch<bool>) -> Self {
        self.store = value;
        self
    }
    pub fn stream(mut self, value: Patch<bool>) -> Self {
        self.stream = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputCreateResponse> {
        Ok(GatewayInferenceInputCreateResponse {
            metadata: self.metadata,
            temperature: self.temperature,
            top_p: self.top_p,
            user: self.user,
            previous_response_id: self.previous_response_id,
            model: self
                .model
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            reasoning: self.reasoning,
            max_output_tokens: self.max_output_tokens,
            instructions: self.instructions,
            text: self.text,
            tools: self.tools,
            tool_choice: self.tool_choice,
            truncation: self.truncation,
            input: self
                .input
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            include: self.include,
            parallel_tool_calls: self.parallel_tool_calls,
            store: self.store,
            stream: self.stream,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputCreateResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCreateResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCreateResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCreateResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003564`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateResponseInput {
    Variant1(String),
    Variant2(Vec<GatewayInferenceInputInputItem>),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputCreateResponseInput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateResponseInput([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003428`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCreateResponseText {
    #[serde(rename = "format", default)]
    pub format: Optional<GatewayInferenceInputTextResponseFormatConfiguration>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputCreateResponseText {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["format"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.format.is_unset() {
            map.serialize_entry("format", &self.format)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputCreateResponseText {
    pub fn builder() -> GatewayInferenceInputCreateResponseTextBuilder {
        GatewayInferenceInputCreateResponseTextBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003428";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCreateResponseTextBuilder {
    format: Optional<GatewayInferenceInputTextResponseFormatConfiguration>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputCreateResponseTextBuilder {
    pub fn format(
        mut self,
        value: Optional<GatewayInferenceInputTextResponseFormatConfiguration>,
    ) -> Self {
        self.format = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputCreateResponseText> {
        Ok(GatewayInferenceInputCreateResponseText {
            format: self.format,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputCreateResponseText> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCreateResponseText::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCreateResponseTextBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateResponseTextBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCreateResponseText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateResponseText([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003540`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateResponseToolChoice {
    Variant1(GatewayInferenceInputToolChoiceOptions),
    Variant2(GatewayInferenceInputToolChoiceTypes),
    Variant3(GatewayInferenceInputToolChoiceFunction),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputCreateResponseToolChoice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateResponseToolChoice([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003561`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateResponseTruncation {
    Auto,
    Disabled,
    Unknown(String),
}
impl GatewayInferenceInputCreateResponseTruncation {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Auto => "auto",
            Self::Disabled => "disabled",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputCreateResponseTruncation {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputCreateResponseTruncation {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "auto" => Self::Auto,
            "disabled" => Self::Disabled,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputCreateResponseTruncation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateResponseTruncation([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004745`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCreateSpeechRequest {
    #[serde(rename = "model")]
    pub model: GatewayInferenceInputCreateSpeechRequestModel,
    #[serde(rename = "input")]
    pub input: String,
    #[serde(rename = "voice")]
    pub voice: GatewayInferenceInputCreateSpeechRequestVoice,
    #[serde(rename = "response_format", default)]
    pub response_format: Optional<GatewayInferenceInputCreateSpeechRequestResponseFormat>,
    #[serde(rename = "speed", default)]
    pub speed: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputCreateSpeechRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["model", "input", "voice", "response_format", "speed"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("model", &self.model)?;
        map.serialize_entry("input", &self.input)?;
        map.serialize_entry("voice", &self.voice)?;
        if !self.response_format.is_unset() {
            map.serialize_entry("response_format", &self.response_format)?;
        }
        if !self.speed.is_unset() {
            map.serialize_entry("speed", &self.speed)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputCreateSpeechRequest {
    pub fn builder() -> GatewayInferenceInputCreateSpeechRequestBuilder {
        GatewayInferenceInputCreateSpeechRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004745";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCreateSpeechRequestBuilder {
    model: Option<GatewayInferenceInputCreateSpeechRequestModel>,
    input: Option<String>,
    voice: Option<GatewayInferenceInputCreateSpeechRequestVoice>,
    response_format: Optional<GatewayInferenceInputCreateSpeechRequestResponseFormat>,
    speed: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputCreateSpeechRequestBuilder {
    pub fn model(mut self, value: GatewayInferenceInputCreateSpeechRequestModel) -> Self {
        self.model = Some(value);
        self
    }
    pub fn input(mut self, value: String) -> Self {
        self.input = Some(value);
        self
    }
    pub fn voice(mut self, value: GatewayInferenceInputCreateSpeechRequestVoice) -> Self {
        self.voice = Some(value);
        self
    }
    pub fn response_format(
        mut self,
        value: Optional<GatewayInferenceInputCreateSpeechRequestResponseFormat>,
    ) -> Self {
        self.response_format = value;
        self
    }
    pub fn speed(mut self, value: Optional<FiniteNumber>) -> Self {
        self.speed = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputCreateSpeechRequest> {
        Ok(GatewayInferenceInputCreateSpeechRequest {
            model: self
                .model
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            input: self
                .input
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            voice: self
                .voice
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            response_format: self.response_format,
            speed: self.speed,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputCreateSpeechRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCreateSpeechRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCreateSpeechRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateSpeechRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCreateSpeechRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateSpeechRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004748`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateSpeechRequestModel {
    Variant1(String),
    Variant2(GatewayInferenceInputCreateSpeechRequestModelVariant2),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputCreateSpeechRequestModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateSpeechRequestModel([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004750`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateSpeechRequestModelVariant2 {
    Tts1,
    Tts1Hd,
    Unknown(String),
}
impl GatewayInferenceInputCreateSpeechRequestModelVariant2 {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Tts1 => "tts-1",
            Self::Tts1Hd => "tts-1-hd",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputCreateSpeechRequestModelVariant2 {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputCreateSpeechRequestModelVariant2 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "tts-1" => Self::Tts1,
            "tts-1-hd" => Self::Tts1Hd,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputCreateSpeechRequestModelVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateSpeechRequestModelVariant2([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004762`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateSpeechRequestResponseFormat {
    Mp3,
    Opus,
    Aac,
    Flac,
    Wav,
    Pcm,
    Unknown(String),
}
impl GatewayInferenceInputCreateSpeechRequestResponseFormat {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Mp3 => "mp3",
            Self::Opus => "opus",
            Self::Aac => "aac",
            Self::Flac => "flac",
            Self::Wav => "wav",
            Self::Pcm => "pcm",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputCreateSpeechRequestResponseFormat {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputCreateSpeechRequestResponseFormat {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "mp3" => Self::Mp3,
            "opus" => Self::Opus,
            "aac" => Self::Aac,
            "flac" => Self::Flac,
            "wav" => Self::Wav,
            "pcm" => Self::Pcm,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputCreateSpeechRequestResponseFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateSpeechRequestResponseFormat([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004754`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateSpeechRequestVoice {
    Alloy,
    Echo,
    Fable,
    Onyx,
    Nova,
    Shimmer,
    Unknown(String),
}
impl GatewayInferenceInputCreateSpeechRequestVoice {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Alloy => "alloy",
            Self::Echo => "echo",
            Self::Fable => "fable",
            Self::Onyx => "onyx",
            Self::Nova => "nova",
            Self::Shimmer => "shimmer",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputCreateSpeechRequestVoice {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputCreateSpeechRequestVoice {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "alloy" => Self::Alloy,
            "echo" => Self::Echo,
            "fable" => Self::Fable,
            "onyx" => Self::Onyx,
            "nova" => Self::Nova,
            "shimmer" => Self::Shimmer,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputCreateSpeechRequestVoice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateSpeechRequestVoice([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004771`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCreateTranscriptionRequest {
    #[serde(rename = "file")]
    pub file: BinaryFile,
    #[serde(rename = "model")]
    pub model: GatewayInferenceInputCreateTranscriptionRequestModel,
    #[serde(rename = "language", default)]
    pub language: Optional<String>,
    #[serde(rename = "prompt", default)]
    pub prompt: Optional<String>,
    #[serde(rename = "response_format", default)]
    pub response_format: Optional<GatewayInferenceInputCreateTranscriptionRequestResponseFormat>,
    #[serde(rename = "temperature", default)]
    pub temperature: Optional<FiniteNumber>,
    #[serde(rename = "timestamp_granularities[]", default)]
    pub timestamp_granularities__:
        Optional<Vec<GatewayInferenceInputCreateTranscriptionRequestTimestampGranularitiesItem>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputCreateTranscriptionRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "file",
            "model",
            "language",
            "prompt",
            "response_format",
            "temperature",
            "timestamp_granularities[]",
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
        map.serialize_entry("file", &self.file)?;
        map.serialize_entry("model", &self.model)?;
        if !self.language.is_unset() {
            map.serialize_entry("language", &self.language)?;
        }
        if !self.prompt.is_unset() {
            map.serialize_entry("prompt", &self.prompt)?;
        }
        if !self.response_format.is_unset() {
            map.serialize_entry("response_format", &self.response_format)?;
        }
        if !self.temperature.is_unset() {
            map.serialize_entry("temperature", &self.temperature)?;
        }
        if !self.timestamp_granularities__.is_unset() {
            map.serialize_entry("timestamp_granularities[]", &self.timestamp_granularities__)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputCreateTranscriptionRequest {
    pub fn builder() -> GatewayInferenceInputCreateTranscriptionRequestBuilder {
        GatewayInferenceInputCreateTranscriptionRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004771";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCreateTranscriptionRequestBuilder {
    file: Option<BinaryFile>,
    model: Option<GatewayInferenceInputCreateTranscriptionRequestModel>,
    language: Optional<String>,
    prompt: Optional<String>,
    response_format: Optional<GatewayInferenceInputCreateTranscriptionRequestResponseFormat>,
    temperature: Optional<FiniteNumber>,
    timestamp_granularities__:
        Optional<Vec<GatewayInferenceInputCreateTranscriptionRequestTimestampGranularitiesItem>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputCreateTranscriptionRequestBuilder {
    pub fn file(mut self, value: BinaryFile) -> Self {
        self.file = Some(value);
        self
    }
    pub fn model(mut self, value: GatewayInferenceInputCreateTranscriptionRequestModel) -> Self {
        self.model = Some(value);
        self
    }
    pub fn language(mut self, value: Optional<String>) -> Self {
        self.language = value;
        self
    }
    pub fn prompt(mut self, value: Optional<String>) -> Self {
        self.prompt = value;
        self
    }
    pub fn response_format(
        mut self,
        value: Optional<GatewayInferenceInputCreateTranscriptionRequestResponseFormat>,
    ) -> Self {
        self.response_format = value;
        self
    }
    pub fn temperature(mut self, value: Optional<FiniteNumber>) -> Self {
        self.temperature = value;
        self
    }
    pub fn timestamp_granularities__(
        mut self,
        value: Optional<
            Vec<GatewayInferenceInputCreateTranscriptionRequestTimestampGranularitiesItem>,
        >,
    ) -> Self {
        self.timestamp_granularities__ = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputCreateTranscriptionRequest> {
        Ok(GatewayInferenceInputCreateTranscriptionRequest {
            file: self
                .file
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            model: self
                .model
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            language: self.language,
            prompt: self.prompt,
            response_format: self.response_format,
            temperature: self.temperature,
            timestamp_granularities__: self.timestamp_granularities__,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for GatewayInferenceInputCreateTranscriptionRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateTranscriptionRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCreateTranscriptionRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateTranscriptionRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004776`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateTranscriptionRequestModel {
    Variant1(String),
    Variant2(GatewayInferenceInputCreateTranscriptionRequestModelVariant2),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputCreateTranscriptionRequestModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateTranscriptionRequestModel([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004778`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateTranscriptionRequestModelVariant2 {
    Whisper1,
}
impl GatewayInferenceInputCreateTranscriptionRequestModelVariant2 {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Whisper1 => "whisper-1",
        }
    }
}
impl Serialize for GatewayInferenceInputCreateTranscriptionRequestModelVariant2 {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputCreateTranscriptionRequestModelVariant2 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "whisper-1" => Ok(Self::Whisper1),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputCreateTranscriptionRequestModelVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateTranscriptionRequestModelVariant2([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004784`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateTranscriptionRequestResponseFormat {
    Json,
    Text,
    Srt,
    VerboseJson,
    Vtt,
    Unknown(String),
}
impl GatewayInferenceInputCreateTranscriptionRequestResponseFormat {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Json => "json",
            Self::Text => "text",
            Self::Srt => "srt",
            Self::VerboseJson => "verbose_json",
            Self::Vtt => "vtt",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputCreateTranscriptionRequestResponseFormat {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputCreateTranscriptionRequestResponseFormat {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "json" => Self::Json,
            "text" => Self::Text,
            "srt" => Self::Srt,
            "verbose_json" => Self::VerboseJson,
            "vtt" => Self::Vtt,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputCreateTranscriptionRequestResponseFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateTranscriptionRequestResponseFormat([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004794`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateTranscriptionRequestTimestampGranularitiesItem {
    Word,
    Segment,
    Unknown(String),
}
impl GatewayInferenceInputCreateTranscriptionRequestTimestampGranularitiesItem {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Word => "word",
            Self::Segment => "segment",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputCreateTranscriptionRequestTimestampGranularitiesItem {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de>
    for GatewayInferenceInputCreateTranscriptionRequestTimestampGranularitiesItem
{
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "word" => Self::Word,
            "segment" => Self::Segment,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputCreateTranscriptionRequestTimestampGranularitiesItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceInputCreateTranscriptionRequestTimestampGranularitiesItem([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s004833`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCreateTranslationRequest {
    #[serde(rename = "file")]
    pub file: BinaryFile,
    #[serde(rename = "model")]
    pub model: GatewayInferenceInputCreateTranslationRequestModel,
    #[serde(rename = "prompt", default)]
    pub prompt: Optional<String>,
    #[serde(rename = "response_format", default)]
    pub response_format: Optional<String>,
    #[serde(rename = "temperature", default)]
    pub temperature: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputCreateTranslationRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["file", "model", "prompt", "response_format", "temperature"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("file", &self.file)?;
        map.serialize_entry("model", &self.model)?;
        if !self.prompt.is_unset() {
            map.serialize_entry("prompt", &self.prompt)?;
        }
        if !self.response_format.is_unset() {
            map.serialize_entry("response_format", &self.response_format)?;
        }
        if !self.temperature.is_unset() {
            map.serialize_entry("temperature", &self.temperature)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputCreateTranslationRequest {
    pub fn builder() -> GatewayInferenceInputCreateTranslationRequestBuilder {
        GatewayInferenceInputCreateTranslationRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004833";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCreateTranslationRequestBuilder {
    file: Option<BinaryFile>,
    model: Option<GatewayInferenceInputCreateTranslationRequestModel>,
    prompt: Optional<String>,
    response_format: Optional<String>,
    temperature: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputCreateTranslationRequestBuilder {
    pub fn file(mut self, value: BinaryFile) -> Self {
        self.file = Some(value);
        self
    }
    pub fn model(mut self, value: GatewayInferenceInputCreateTranslationRequestModel) -> Self {
        self.model = Some(value);
        self
    }
    pub fn prompt(mut self, value: Optional<String>) -> Self {
        self.prompt = value;
        self
    }
    pub fn response_format(mut self, value: Optional<String>) -> Self {
        self.response_format = value;
        self
    }
    pub fn temperature(mut self, value: Optional<FiniteNumber>) -> Self {
        self.temperature = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputCreateTranslationRequest> {
        Ok(GatewayInferenceInputCreateTranslationRequest {
            file: self
                .file
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            model: self
                .model
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            prompt: self.prompt,
            response_format: self.response_format,
            temperature: self.temperature,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for GatewayInferenceInputCreateTranslationRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateTranslationRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCreateTranslationRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateTranslationRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004838`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateTranslationRequestModel {
    Variant1(String),
    Variant2(GatewayInferenceInputCreateTranslationRequestModelVariant2),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputCreateTranslationRequestModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateTranslationRequestModel([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004840`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateTranslationRequestModelVariant2 {
    Whisper1,
}
impl GatewayInferenceInputCreateTranslationRequestModelVariant2 {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Whisper1 => "whisper-1",
        }
    }
}
impl Serialize for GatewayInferenceInputCreateTranslationRequestModelVariant2 {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputCreateTranslationRequestModelVariant2 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "whisper-1" => Ok(Self::Whisper1),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputCreateTranslationRequestModelVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateTranslationRequestModelVariant2([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005565`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCreateVectorStoreFileBatchRequest {
    #[serde(rename = "file_ids")]
    pub file_ids: Vec<String>,
    #[serde(rename = "chunking_strategy", default)]
    pub chunking_strategy: Optional<GatewayInferenceInputChunkingStrategyRequestParam>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputCreateVectorStoreFileBatchRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["file_ids", "chunking_strategy"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("file_ids", &self.file_ids)?;
        if !self.chunking_strategy.is_unset() {
            map.serialize_entry("chunking_strategy", &self.chunking_strategy)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputCreateVectorStoreFileBatchRequest {
    pub fn builder() -> GatewayInferenceInputCreateVectorStoreFileBatchRequestBuilder {
        GatewayInferenceInputCreateVectorStoreFileBatchRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005565";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCreateVectorStoreFileBatchRequestBuilder {
    file_ids: Option<Vec<String>>,
    chunking_strategy: Optional<GatewayInferenceInputChunkingStrategyRequestParam>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputCreateVectorStoreFileBatchRequestBuilder {
    pub fn file_ids(mut self, value: Vec<String>) -> Self {
        self.file_ids = Some(value);
        self
    }
    pub fn chunking_strategy(
        mut self,
        value: Optional<GatewayInferenceInputChunkingStrategyRequestParam>,
    ) -> Self {
        self.chunking_strategy = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputCreateVectorStoreFileBatchRequest> {
        Ok(GatewayInferenceInputCreateVectorStoreFileBatchRequest {
            file_ids: self
                .file_ids
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            chunking_strategy: self.chunking_strategy,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputCreateVectorStoreFileBatchRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCreateVectorStoreFileBatchRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCreateVectorStoreFileBatchRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateVectorStoreFileBatchRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCreateVectorStoreFileBatchRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateVectorStoreFileBatchRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005552`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCreateVectorStoreFileRequest {
    #[serde(rename = "file_id")]
    pub file_id: String,
    #[serde(rename = "chunking_strategy", default)]
    pub chunking_strategy: Optional<GatewayInferenceInputChunkingStrategyRequestParam>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputCreateVectorStoreFileRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["file_id", "chunking_strategy"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("file_id", &self.file_id)?;
        if !self.chunking_strategy.is_unset() {
            map.serialize_entry("chunking_strategy", &self.chunking_strategy)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputCreateVectorStoreFileRequest {
    pub fn builder() -> GatewayInferenceInputCreateVectorStoreFileRequestBuilder {
        GatewayInferenceInputCreateVectorStoreFileRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005552";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCreateVectorStoreFileRequestBuilder {
    file_id: Option<String>,
    chunking_strategy: Optional<GatewayInferenceInputChunkingStrategyRequestParam>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputCreateVectorStoreFileRequestBuilder {
    pub fn file_id(mut self, value: String) -> Self {
        self.file_id = Some(value);
        self
    }
    pub fn chunking_strategy(
        mut self,
        value: Optional<GatewayInferenceInputChunkingStrategyRequestParam>,
    ) -> Self {
        self.chunking_strategy = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputCreateVectorStoreFileRequest> {
        Ok(GatewayInferenceInputCreateVectorStoreFileRequest {
            file_id: self
                .file_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            chunking_strategy: self.chunking_strategy,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputCreateVectorStoreFileRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCreateVectorStoreFileRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCreateVectorStoreFileRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateVectorStoreFileRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCreateVectorStoreFileRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateVectorStoreFileRequest([REDACTED])")
    }
}
