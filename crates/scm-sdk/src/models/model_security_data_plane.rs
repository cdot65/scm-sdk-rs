//! Generated from the pinned Model Security data plane specification (pan.dev 5c22b41).
//! Regenerate with tools/generate_models.py; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::support::*;
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract for vendor schema `s_pan5c22_msd_7145008a8a17d288d49f5eac`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AnalysisType {
    Static,
    Dynamic,
    Unknown(String),
}
impl AnalysisType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Static => "static",
            Self::Dynamic => "dynamic",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for AnalysisType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for AnalysisType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "static" => Self::Static,
            "dynamic" => Self::Dynamic,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for AnalysisType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnalysisType([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_52ef42e549848dfa9bf5f882`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ArtifactList {
    #[serde(rename = "artifacts")]
    pub artifacts: Vec<ArtifactResponse>,
    #[serde(rename = "count_capped", default)]
    pub count_capped: Optional<bool>,
    #[serde(rename = "pagination")]
    pub pagination: Pagination,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ArtifactList {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["artifacts", "count_capped", "pagination"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("artifacts", &self.artifacts)?;
        if !self.count_capped.is_unset() {
            map.serialize_entry("count_capped", &self.count_capped)?;
        }
        map.serialize_entry("pagination", &self.pagination)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ArtifactList {
    pub fn builder() -> ArtifactListBuilder {
        ArtifactListBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msd_52ef42e549848dfa9bf5f882";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ArtifactListBuilder {
    artifacts: Option<Vec<ArtifactResponse>>,
    count_capped: Optional<bool>,
    pagination: Option<Pagination>,
    extensions: Extensions<JsonValue>,
}
impl ArtifactListBuilder {
    pub fn artifacts(mut self, value: Vec<ArtifactResponse>) -> Self {
        self.artifacts = Some(value);
        self
    }
    pub fn count_capped(mut self, value: Optional<bool>) -> Self {
        self.count_capped = value;
        self
    }
    pub fn pagination(mut self, value: Pagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ArtifactList> {
        Ok(ArtifactList {
            artifacts: self
                .artifacts
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            count_capped: self.count_capped,
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ArtifactList> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ArtifactList::parse(value, mode)
    }
}
impl fmt::Debug for ArtifactListBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ArtifactListBuilder([REDACTED])")
    }
}
impl fmt::Debug for ArtifactList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ArtifactList([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_d36686f7855401baa58ec3ba`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ArtifactResponse {
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "latest_version_channels", default)]
    pub latest_version_channels: Patch<Vec<Channel>>,
    #[serde(rename = "latest_version_fingerprint", default)]
    pub latest_version_fingerprint: Patch<String>,
    #[serde(rename = "latest_version_outcome", default)]
    pub latest_version_outcome: Patch<EvalOutcome>,
    #[serde(rename = "latest_version_revision", default)]
    pub latest_version_revision: Patch<String>,
    #[serde(rename = "latest_version_scan_time", default)]
    pub latest_version_scan_time: Patch<String>,
    #[serde(rename = "latest_version_source_types", default)]
    pub latest_version_source_types: Patch<Vec<SourceType>>,
    #[serde(rename = "latest_version_uuid", default)]
    pub latest_version_uuid: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "tsg_id")]
    pub tsg_id: String,
    #[serde(rename = "updated_at")]
    pub updated_at: String,
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ArtifactResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "created_at",
            "latest_version_channels",
            "latest_version_fingerprint",
            "latest_version_outcome",
            "latest_version_revision",
            "latest_version_scan_time",
            "latest_version_source_types",
            "latest_version_uuid",
            "name",
            "tsg_id",
            "updated_at",
            "uuid",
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
        if !self.latest_version_channels.is_unset() {
            map.serialize_entry("latest_version_channels", &self.latest_version_channels)?;
        }
        if !self.latest_version_fingerprint.is_unset() {
            map.serialize_entry(
                "latest_version_fingerprint",
                &self.latest_version_fingerprint,
            )?;
        }
        if !self.latest_version_outcome.is_unset() {
            map.serialize_entry("latest_version_outcome", &self.latest_version_outcome)?;
        }
        if !self.latest_version_revision.is_unset() {
            map.serialize_entry("latest_version_revision", &self.latest_version_revision)?;
        }
        if !self.latest_version_scan_time.is_unset() {
            map.serialize_entry("latest_version_scan_time", &self.latest_version_scan_time)?;
        }
        if !self.latest_version_source_types.is_unset() {
            map.serialize_entry(
                "latest_version_source_types",
                &self.latest_version_source_types,
            )?;
        }
        if !self.latest_version_uuid.is_unset() {
            map.serialize_entry("latest_version_uuid", &self.latest_version_uuid)?;
        }
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("updated_at", &self.updated_at)?;
        map.serialize_entry("uuid", &self.uuid)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ArtifactResponse {
    pub fn builder() -> ArtifactResponseBuilder {
        ArtifactResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msd_d36686f7855401baa58ec3ba";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ArtifactResponseBuilder {
    created_at: Option<String>,
    latest_version_channels: Patch<Vec<Channel>>,
    latest_version_fingerprint: Patch<String>,
    latest_version_outcome: Patch<EvalOutcome>,
    latest_version_revision: Patch<String>,
    latest_version_scan_time: Patch<String>,
    latest_version_source_types: Patch<Vec<SourceType>>,
    latest_version_uuid: Patch<String>,
    name: Option<String>,
    tsg_id: Option<String>,
    updated_at: Option<String>,
    uuid: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl ArtifactResponseBuilder {
    pub fn created_at(mut self, value: String) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn latest_version_channels(mut self, value: Patch<Vec<Channel>>) -> Self {
        self.latest_version_channels = value;
        self
    }
    pub fn latest_version_fingerprint(mut self, value: Patch<String>) -> Self {
        self.latest_version_fingerprint = value;
        self
    }
    pub fn latest_version_outcome(mut self, value: Patch<EvalOutcome>) -> Self {
        self.latest_version_outcome = value;
        self
    }
    pub fn latest_version_revision(mut self, value: Patch<String>) -> Self {
        self.latest_version_revision = value;
        self
    }
    pub fn latest_version_scan_time(mut self, value: Patch<String>) -> Self {
        self.latest_version_scan_time = value;
        self
    }
    pub fn latest_version_source_types(mut self, value: Patch<Vec<SourceType>>) -> Self {
        self.latest_version_source_types = value;
        self
    }
    pub fn latest_version_uuid(mut self, value: Patch<String>) -> Self {
        self.latest_version_uuid = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn tsg_id(mut self, value: String) -> Self {
        self.tsg_id = Some(value);
        self
    }
    pub fn updated_at(mut self, value: String) -> Self {
        self.updated_at = Some(value);
        self
    }
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ArtifactResponse> {
        Ok(ArtifactResponse {
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            latest_version_channels: self.latest_version_channels,
            latest_version_fingerprint: self.latest_version_fingerprint,
            latest_version_outcome: self.latest_version_outcome,
            latest_version_revision: self.latest_version_revision,
            latest_version_scan_time: self.latest_version_scan_time,
            latest_version_source_types: self.latest_version_source_types,
            latest_version_uuid: self.latest_version_uuid,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tsg_id: self
                .tsg_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ArtifactResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ArtifactResponse::parse(value, mode)
    }
}
impl fmt::Debug for ArtifactResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ArtifactResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ArtifactResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ArtifactResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_d6fd842e569a4126eaca9bd6`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ArtifactScanBatchSummary {
    #[serde(rename = "allowed")]
    pub allowed: FiniteNumber,
    #[serde(rename = "blocked")]
    pub blocked: FiniteNumber,
    #[serde(rename = "completed")]
    pub completed: FiniteNumber,
    #[serde(rename = "failed")]
    pub failed: FiniteNumber,
    #[serde(rename = "total")]
    pub total: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ArtifactScanBatchSummary {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["allowed", "blocked", "completed", "failed", "total"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("allowed", &self.allowed)?;
        map.serialize_entry("blocked", &self.blocked)?;
        map.serialize_entry("completed", &self.completed)?;
        map.serialize_entry("failed", &self.failed)?;
        map.serialize_entry("total", &self.total)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ArtifactScanBatchSummary {
    pub fn builder() -> ArtifactScanBatchSummaryBuilder {
        ArtifactScanBatchSummaryBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msd_d6fd842e569a4126eaca9bd6";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ArtifactScanBatchSummaryBuilder {
    allowed: Option<FiniteNumber>,
    blocked: Option<FiniteNumber>,
    completed: Option<FiniteNumber>,
    failed: Option<FiniteNumber>,
    total: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl ArtifactScanBatchSummaryBuilder {
    pub fn allowed(mut self, value: FiniteNumber) -> Self {
        self.allowed = Some(value);
        self
    }
    pub fn blocked(mut self, value: FiniteNumber) -> Self {
        self.blocked = Some(value);
        self
    }
    pub fn completed(mut self, value: FiniteNumber) -> Self {
        self.completed = Some(value);
        self
    }
    pub fn failed(mut self, value: FiniteNumber) -> Self {
        self.failed = Some(value);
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
    pub fn build(self) -> crate::Result<ArtifactScanBatchSummary> {
        Ok(ArtifactScanBatchSummary {
            allowed: self
                .allowed
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            blocked: self
                .blocked
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            completed: self
                .completed
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            failed: self
                .failed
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
    ) -> crate::Result<ArtifactScanBatchSummary> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ArtifactScanBatchSummary::parse(value, mode)
    }
}
impl fmt::Debug for ArtifactScanBatchSummaryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ArtifactScanBatchSummaryBuilder([REDACTED])")
    }
}
impl fmt::Debug for ArtifactScanBatchSummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ArtifactScanBatchSummary([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_4136c74ceb82064cfb08d553`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ArtifactScanCreateRequest {
    #[serde(rename = "artifact_type", default)]
    pub artifact_type: Patch<ArtifactScanCreateRequestArtifactType>,
    #[serde(rename = "channel", default)]
    pub channel: Optional<Channel>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "scsg_uuid", default)]
    pub scsg_uuid: Patch<String>,
    #[serde(rename = "upload")]
    pub upload: UploadSubmission,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ArtifactScanCreateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["artifact_type", "channel", "name", "scsg_uuid", "upload"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.artifact_type.is_unset() {
            map.serialize_entry("artifact_type", &self.artifact_type)?;
        }
        if !self.channel.is_unset() {
            map.serialize_entry("channel", &self.channel)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.scsg_uuid.is_unset() {
            map.serialize_entry("scsg_uuid", &self.scsg_uuid)?;
        }
        map.serialize_entry("upload", &self.upload)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ArtifactScanCreateRequest {
    pub fn builder() -> ArtifactScanCreateRequestBuilder {
        ArtifactScanCreateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msd_4136c74ceb82064cfb08d553";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ArtifactScanCreateRequestBuilder {
    artifact_type: Patch<ArtifactScanCreateRequestArtifactType>,
    channel: Optional<Channel>,
    name: Option<String>,
    scsg_uuid: Patch<String>,
    upload: Option<UploadSubmission>,
    extensions: Extensions<JsonValue>,
}
impl ArtifactScanCreateRequestBuilder {
    pub fn artifact_type(mut self, value: Patch<ArtifactScanCreateRequestArtifactType>) -> Self {
        self.artifact_type = value;
        self
    }
    pub fn channel(mut self, value: Optional<Channel>) -> Self {
        self.channel = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn scsg_uuid(mut self, value: Patch<String>) -> Self {
        self.scsg_uuid = value;
        self
    }
    pub fn upload(mut self, value: UploadSubmission) -> Self {
        self.upload = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ArtifactScanCreateRequest> {
        Ok(ArtifactScanCreateRequest {
            artifact_type: self.artifact_type,
            channel: self.channel,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            scsg_uuid: self.scsg_uuid,
            upload: self
                .upload
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ArtifactScanCreateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ArtifactScanCreateRequest::parse(value, mode)
    }
}
impl fmt::Debug for ArtifactScanCreateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ArtifactScanCreateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for ArtifactScanCreateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ArtifactScanCreateRequest([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_5a5d6232ffe4411728734dcf`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ArtifactScanCreateRequestArtifactType {
    SKILL,
    Unknown(String),
}
impl ArtifactScanCreateRequestArtifactType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::SKILL => "SKILL",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for ArtifactScanCreateRequestArtifactType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ArtifactScanCreateRequestArtifactType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "SKILL" => Self::SKILL,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ArtifactScanCreateRequestArtifactType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ArtifactScanCreateRequestArtifactType([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_61d1ee04badd0e6884240601`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ArtifactScanDetailResponse {
    #[serde(rename = "artifact_type", default)]
    pub artifact_type: Patch<SupplyChainArtifactType>,
    #[serde(rename = "artifact_uuid", default)]
    pub artifact_uuid: Patch<String>,
    #[serde(rename = "artifact_version_uuid", default)]
    pub artifact_version_uuid: Patch<String>,
    #[serde(rename = "batch_summary", default)]
    pub batch_summary: Patch<ArtifactScanBatchSummary>,
    #[serde(rename = "channel")]
    pub channel: Channel,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "duration_seconds", default)]
    pub duration_seconds: Patch<FiniteNumber>,
    #[serde(rename = "error_message", default)]
    pub error_message: Patch<String>,
    #[serde(rename = "eval_outcome", default)]
    pub eval_outcome: Patch<EvalOutcome>,
    #[serde(rename = "eval_summary", default)]
    pub eval_summary: Patch<ArtifactScanEvalSummary>,
    #[serde(rename = "fingerprint", default)]
    pub fingerprint: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "parent_uuid", default)]
    pub parent_uuid: Patch<String>,
    #[serde(rename = "scsg_name", default)]
    pub scsg_name: Patch<String>,
    #[serde(rename = "scsg_uuid", default)]
    pub scsg_uuid: Patch<String>,
    #[serde(rename = "source_type")]
    pub source_type: SourceType,
    #[serde(rename = "status")]
    pub status: SupplyChainArtifactScanStatus,
    #[serde(rename = "tsg_id")]
    pub tsg_id: String,
    #[serde(rename = "updated_at")]
    pub updated_at: String,
    #[serde(rename = "uri", default)]
    pub uri: Patch<String>,
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ArtifactScanDetailResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "artifact_type",
            "artifact_uuid",
            "artifact_version_uuid",
            "batch_summary",
            "channel",
            "created_at",
            "duration_seconds",
            "error_message",
            "eval_outcome",
            "eval_summary",
            "fingerprint",
            "name",
            "parent_uuid",
            "scsg_name",
            "scsg_uuid",
            "source_type",
            "status",
            "tsg_id",
            "updated_at",
            "uri",
            "uuid",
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
        if !self.artifact_type.is_unset() {
            map.serialize_entry("artifact_type", &self.artifact_type)?;
        }
        if !self.artifact_uuid.is_unset() {
            map.serialize_entry("artifact_uuid", &self.artifact_uuid)?;
        }
        if !self.artifact_version_uuid.is_unset() {
            map.serialize_entry("artifact_version_uuid", &self.artifact_version_uuid)?;
        }
        if !self.batch_summary.is_unset() {
            map.serialize_entry("batch_summary", &self.batch_summary)?;
        }
        map.serialize_entry("channel", &self.channel)?;
        map.serialize_entry("created_at", &self.created_at)?;
        if !self.duration_seconds.is_unset() {
            map.serialize_entry("duration_seconds", &self.duration_seconds)?;
        }
        if !self.error_message.is_unset() {
            map.serialize_entry("error_message", &self.error_message)?;
        }
        if !self.eval_outcome.is_unset() {
            map.serialize_entry("eval_outcome", &self.eval_outcome)?;
        }
        if !self.eval_summary.is_unset() {
            map.serialize_entry("eval_summary", &self.eval_summary)?;
        }
        if !self.fingerprint.is_unset() {
            map.serialize_entry("fingerprint", &self.fingerprint)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.parent_uuid.is_unset() {
            map.serialize_entry("parent_uuid", &self.parent_uuid)?;
        }
        if !self.scsg_name.is_unset() {
            map.serialize_entry("scsg_name", &self.scsg_name)?;
        }
        if !self.scsg_uuid.is_unset() {
            map.serialize_entry("scsg_uuid", &self.scsg_uuid)?;
        }
        map.serialize_entry("source_type", &self.source_type)?;
        map.serialize_entry("status", &self.status)?;
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("updated_at", &self.updated_at)?;
        if !self.uri.is_unset() {
            map.serialize_entry("uri", &self.uri)?;
        }
        map.serialize_entry("uuid", &self.uuid)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ArtifactScanDetailResponse {
    pub fn builder() -> ArtifactScanDetailResponseBuilder {
        ArtifactScanDetailResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msd_61d1ee04badd0e6884240601";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ArtifactScanDetailResponseBuilder {
    artifact_type: Patch<SupplyChainArtifactType>,
    artifact_uuid: Patch<String>,
    artifact_version_uuid: Patch<String>,
    batch_summary: Patch<ArtifactScanBatchSummary>,
    channel: Option<Channel>,
    created_at: Option<String>,
    duration_seconds: Patch<FiniteNumber>,
    error_message: Patch<String>,
    eval_outcome: Patch<EvalOutcome>,
    eval_summary: Patch<ArtifactScanEvalSummary>,
    fingerprint: Patch<String>,
    name: Option<String>,
    parent_uuid: Patch<String>,
    scsg_name: Patch<String>,
    scsg_uuid: Patch<String>,
    source_type: Option<SourceType>,
    status: Option<SupplyChainArtifactScanStatus>,
    tsg_id: Option<String>,
    updated_at: Option<String>,
    uri: Patch<String>,
    uuid: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl ArtifactScanDetailResponseBuilder {
    pub fn artifact_type(mut self, value: Patch<SupplyChainArtifactType>) -> Self {
        self.artifact_type = value;
        self
    }
    pub fn artifact_uuid(mut self, value: Patch<String>) -> Self {
        self.artifact_uuid = value;
        self
    }
    pub fn artifact_version_uuid(mut self, value: Patch<String>) -> Self {
        self.artifact_version_uuid = value;
        self
    }
    pub fn batch_summary(mut self, value: Patch<ArtifactScanBatchSummary>) -> Self {
        self.batch_summary = value;
        self
    }
    pub fn channel(mut self, value: Channel) -> Self {
        self.channel = Some(value);
        self
    }
    pub fn created_at(mut self, value: String) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn duration_seconds(mut self, value: Patch<FiniteNumber>) -> Self {
        self.duration_seconds = value;
        self
    }
    pub fn error_message(mut self, value: Patch<String>) -> Self {
        self.error_message = value;
        self
    }
    pub fn eval_outcome(mut self, value: Patch<EvalOutcome>) -> Self {
        self.eval_outcome = value;
        self
    }
    pub fn eval_summary(mut self, value: Patch<ArtifactScanEvalSummary>) -> Self {
        self.eval_summary = value;
        self
    }
    pub fn fingerprint(mut self, value: Patch<String>) -> Self {
        self.fingerprint = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn parent_uuid(mut self, value: Patch<String>) -> Self {
        self.parent_uuid = value;
        self
    }
    pub fn scsg_name(mut self, value: Patch<String>) -> Self {
        self.scsg_name = value;
        self
    }
    pub fn scsg_uuid(mut self, value: Patch<String>) -> Self {
        self.scsg_uuid = value;
        self
    }
    pub fn source_type(mut self, value: SourceType) -> Self {
        self.source_type = Some(value);
        self
    }
    pub fn status(mut self, value: SupplyChainArtifactScanStatus) -> Self {
        self.status = Some(value);
        self
    }
    pub fn tsg_id(mut self, value: String) -> Self {
        self.tsg_id = Some(value);
        self
    }
    pub fn updated_at(mut self, value: String) -> Self {
        self.updated_at = Some(value);
        self
    }
    pub fn uri(mut self, value: Patch<String>) -> Self {
        self.uri = value;
        self
    }
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ArtifactScanDetailResponse> {
        Ok(ArtifactScanDetailResponse {
            artifact_type: self.artifact_type,
            artifact_uuid: self.artifact_uuid,
            artifact_version_uuid: self.artifact_version_uuid,
            batch_summary: self.batch_summary,
            channel: self
                .channel
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            duration_seconds: self.duration_seconds,
            error_message: self.error_message,
            eval_outcome: self.eval_outcome,
            eval_summary: self.eval_summary,
            fingerprint: self.fingerprint,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            parent_uuid: self.parent_uuid,
            scsg_name: self.scsg_name,
            scsg_uuid: self.scsg_uuid,
            source_type: self
                .source_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tsg_id: self
                .tsg_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            uri: self.uri,
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ArtifactScanDetailResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ArtifactScanDetailResponse::parse(value, mode)
    }
}
impl fmt::Debug for ArtifactScanDetailResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ArtifactScanDetailResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ArtifactScanDetailResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ArtifactScanDetailResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_df1af94461f8592f6d28accd`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ArtifactScanEvalSummary {
    #[serde(rename = "override_applied", default)]
    pub override_applied: Optional<bool>,
    #[serde(rename = "rules_failed", default)]
    pub rules_failed: Optional<FiniteNumber>,
    #[serde(rename = "rules_passed", default)]
    pub rules_passed: Optional<FiniteNumber>,
    #[serde(rename = "total_rules", default)]
    pub total_rules: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ArtifactScanEvalSummary {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "override_applied",
            "rules_failed",
            "rules_passed",
            "total_rules",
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
        if !self.override_applied.is_unset() {
            map.serialize_entry("override_applied", &self.override_applied)?;
        }
        if !self.rules_failed.is_unset() {
            map.serialize_entry("rules_failed", &self.rules_failed)?;
        }
        if !self.rules_passed.is_unset() {
            map.serialize_entry("rules_passed", &self.rules_passed)?;
        }
        if !self.total_rules.is_unset() {
            map.serialize_entry("total_rules", &self.total_rules)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ArtifactScanEvalSummary {
    pub fn builder() -> ArtifactScanEvalSummaryBuilder {
        ArtifactScanEvalSummaryBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msd_df1af94461f8592f6d28accd";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ArtifactScanEvalSummaryBuilder {
    override_applied: Optional<bool>,
    rules_failed: Optional<FiniteNumber>,
    rules_passed: Optional<FiniteNumber>,
    total_rules: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl ArtifactScanEvalSummaryBuilder {
    pub fn override_applied(mut self, value: Optional<bool>) -> Self {
        self.override_applied = value;
        self
    }
    pub fn rules_failed(mut self, value: Optional<FiniteNumber>) -> Self {
        self.rules_failed = value;
        self
    }
    pub fn rules_passed(mut self, value: Optional<FiniteNumber>) -> Self {
        self.rules_passed = value;
        self
    }
    pub fn total_rules(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total_rules = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ArtifactScanEvalSummary> {
        Ok(ArtifactScanEvalSummary {
            override_applied: self.override_applied,
            rules_failed: self.rules_failed,
            rules_passed: self.rules_passed,
            total_rules: self.total_rules,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ArtifactScanEvalSummary> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ArtifactScanEvalSummary::parse(value, mode)
    }
}
impl fmt::Debug for ArtifactScanEvalSummaryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ArtifactScanEvalSummaryBuilder([REDACTED])")
    }
}
impl fmt::Debug for ArtifactScanEvalSummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ArtifactScanEvalSummary([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_4642393f3e9a70a3c2e8af87`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ArtifactScanList {
    #[serde(rename = "count_capped", default)]
    pub count_capped: Optional<bool>,
    #[serde(rename = "pagination")]
    pub pagination: Pagination,
    #[serde(rename = "scans")]
    pub scans: Vec<ArtifactScanDetailResponse>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ArtifactScanList {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["count_capped", "pagination", "scans"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.count_capped.is_unset() {
            map.serialize_entry("count_capped", &self.count_capped)?;
        }
        map.serialize_entry("pagination", &self.pagination)?;
        map.serialize_entry("scans", &self.scans)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ArtifactScanList {
    pub fn builder() -> ArtifactScanListBuilder {
        ArtifactScanListBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msd_4642393f3e9a70a3c2e8af87";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ArtifactScanListBuilder {
    count_capped: Optional<bool>,
    pagination: Option<Pagination>,
    scans: Option<Vec<ArtifactScanDetailResponse>>,
    extensions: Extensions<JsonValue>,
}
impl ArtifactScanListBuilder {
    pub fn count_capped(mut self, value: Optional<bool>) -> Self {
        self.count_capped = value;
        self
    }
    pub fn pagination(mut self, value: Pagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn scans(mut self, value: Vec<ArtifactScanDetailResponse>) -> Self {
        self.scans = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ArtifactScanList> {
        Ok(ArtifactScanList {
            count_capped: self.count_capped,
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            scans: self
                .scans
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ArtifactScanList> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ArtifactScanList::parse(value, mode)
    }
}
impl fmt::Debug for ArtifactScanListBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ArtifactScanListBuilder([REDACTED])")
    }
}
impl fmt::Debug for ArtifactScanList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ArtifactScanList([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_12771a7b9d5458e86588f0d9`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ArtifactScanLookupRequest {
    #[serde(rename = "channel", default)]
    pub channel: Optional<Channel>,
    #[serde(rename = "fingerprint")]
    pub fingerprint: String,
    #[serde(rename = "scsg_uuid")]
    pub scsg_uuid: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ArtifactScanLookupRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["channel", "fingerprint", "scsg_uuid"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.channel.is_unset() {
            map.serialize_entry("channel", &self.channel)?;
        }
        map.serialize_entry("fingerprint", &self.fingerprint)?;
        map.serialize_entry("scsg_uuid", &self.scsg_uuid)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ArtifactScanLookupRequest {
    pub fn builder() -> ArtifactScanLookupRequestBuilder {
        ArtifactScanLookupRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msd_12771a7b9d5458e86588f0d9";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ArtifactScanLookupRequestBuilder {
    channel: Optional<Channel>,
    fingerprint: Option<String>,
    scsg_uuid: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl ArtifactScanLookupRequestBuilder {
    pub fn channel(mut self, value: Optional<Channel>) -> Self {
        self.channel = value;
        self
    }
    pub fn fingerprint(mut self, value: String) -> Self {
        self.fingerprint = Some(value);
        self
    }
    pub fn scsg_uuid(mut self, value: String) -> Self {
        self.scsg_uuid = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ArtifactScanLookupRequest> {
        Ok(ArtifactScanLookupRequest {
            channel: self.channel,
            fingerprint: self
                .fingerprint
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            scsg_uuid: self
                .scsg_uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ArtifactScanLookupRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ArtifactScanLookupRequest::parse(value, mode)
    }
}
impl fmt::Debug for ArtifactScanLookupRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ArtifactScanLookupRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for ArtifactScanLookupRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ArtifactScanLookupRequest([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_de53eb97b809e404f18d0b9c`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ArtifactScanUploadUrlResponse {
    #[serde(rename = "scan_uuid")]
    pub scan_uuid: String,
    #[serde(rename = "upload_expires_at")]
    pub upload_expires_at: String,
    #[serde(rename = "upload_headers")]
    pub upload_headers: TypedMap<String>,
    #[serde(rename = "upload_url")]
    pub upload_url: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ArtifactScanUploadUrlResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "scan_uuid",
            "upload_expires_at",
            "upload_headers",
            "upload_url",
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
        map.serialize_entry("scan_uuid", &self.scan_uuid)?;
        map.serialize_entry("upload_expires_at", &self.upload_expires_at)?;
        map.serialize_entry("upload_headers", &self.upload_headers)?;
        map.serialize_entry("upload_url", &self.upload_url)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ArtifactScanUploadUrlResponse {
    pub fn builder() -> ArtifactScanUploadUrlResponseBuilder {
        ArtifactScanUploadUrlResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msd_de53eb97b809e404f18d0b9c";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ArtifactScanUploadUrlResponseBuilder {
    scan_uuid: Option<String>,
    upload_expires_at: Option<String>,
    upload_headers: Option<TypedMap<String>>,
    upload_url: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl ArtifactScanUploadUrlResponseBuilder {
    pub fn scan_uuid(mut self, value: String) -> Self {
        self.scan_uuid = Some(value);
        self
    }
    pub fn upload_expires_at(mut self, value: String) -> Self {
        self.upload_expires_at = Some(value);
        self
    }
    pub fn upload_headers(mut self, value: TypedMap<String>) -> Self {
        self.upload_headers = Some(value);
        self
    }
    pub fn upload_url(mut self, value: String) -> Self {
        self.upload_url = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ArtifactScanUploadUrlResponse> {
        Ok(ArtifactScanUploadUrlResponse {
            scan_uuid: self
                .scan_uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            upload_expires_at: self
                .upload_expires_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            upload_headers: self
                .upload_headers
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            upload_url: self
                .upload_url
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ArtifactScanUploadUrlResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ArtifactScanUploadUrlResponse::parse(value, mode)
    }
}
impl fmt::Debug for ArtifactScanUploadUrlResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ArtifactScanUploadUrlResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ArtifactScanUploadUrlResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ArtifactScanUploadUrlResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_8d2dd17b651c1c755d1d03fd`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Channel {
    UI,
    SDK,
    CICD,
    API,
    Unknown(String),
}
impl Channel {
    pub fn as_str(&self) -> &str {
        match self {
            Self::UI => "UI",
            Self::SDK => "SDK",
            Self::CICD => "CI_CD",
            Self::API => "API",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for Channel {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for Channel {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "UI" => Self::UI,
            "SDK" => Self::SDK,
            "CI_CD" => Self::CICD,
            "API" => Self::API,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for Channel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Channel([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_05cfb4fcd4c6bdad9b298865`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DeviceMetadataRequest {
    #[serde(rename = "device_id")]
    pub device_id: String,
    #[serde(rename = "os")]
    pub os: String,
    #[serde(rename = "username")]
    pub username: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DeviceMetadataRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["device_id", "os", "username"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("device_id", &self.device_id)?;
        map.serialize_entry("os", &self.os)?;
        map.serialize_entry("username", &self.username)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DeviceMetadataRequest {
    pub fn builder() -> DeviceMetadataRequestBuilder {
        DeviceMetadataRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msd_05cfb4fcd4c6bdad9b298865";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DeviceMetadataRequestBuilder {
    device_id: Option<String>,
    os: Option<String>,
    username: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl DeviceMetadataRequestBuilder {
    pub fn device_id(mut self, value: String) -> Self {
        self.device_id = Some(value);
        self
    }
    pub fn os(mut self, value: String) -> Self {
        self.os = Some(value);
        self
    }
    pub fn username(mut self, value: String) -> Self {
        self.username = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DeviceMetadataRequest> {
        Ok(DeviceMetadataRequest {
            device_id: self
                .device_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            os: self
                .os
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            username: self
                .username
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DeviceMetadataRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DeviceMetadataRequest::parse(value, mode)
    }
}
impl fmt::Debug for DeviceMetadataRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceMetadataRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for DeviceMetadataRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceMetadataRequest([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_9e72f5d43c506fa99173c8d6`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DeviceMetadataResponse {
    #[serde(rename = "device_id")]
    pub device_id: String,
    #[serde(rename = "os")]
    pub os: String,
    #[serde(rename = "username")]
    pub username: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DeviceMetadataResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["device_id", "os", "username"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("device_id", &self.device_id)?;
        map.serialize_entry("os", &self.os)?;
        map.serialize_entry("username", &self.username)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DeviceMetadataResponse {
    pub fn builder() -> DeviceMetadataResponseBuilder {
        DeviceMetadataResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msd_9e72f5d43c506fa99173c8d6";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DeviceMetadataResponseBuilder {
    device_id: Option<String>,
    os: Option<String>,
    username: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl DeviceMetadataResponseBuilder {
    pub fn device_id(mut self, value: String) -> Self {
        self.device_id = Some(value);
        self
    }
    pub fn os(mut self, value: String) -> Self {
        self.os = Some(value);
        self
    }
    pub fn username(mut self, value: String) -> Self {
        self.username = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DeviceMetadataResponse> {
        Ok(DeviceMetadataResponse {
            device_id: self
                .device_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            os: self
                .os
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            username: self
                .username
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DeviceMetadataResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DeviceMetadataResponse::parse(value, mode)
    }
}
impl fmt::Debug for DeviceMetadataResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceMetadataResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for DeviceMetadataResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceMetadataResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_ec71bac1a4c1f2683d442630`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ErrorCodes {
    UNKNOWNERROR,
    SCANERROR,
    INVALIDRESPONSE,
    ACCESSDENIED,
    MISSINGCREDENTIALS,
    NOSUCHKEY,
    NOSUCHBUCKET,
    INVALIDBUCKETNAME,
    INTERNALERROR,
    SERVICEUNAVAILABLE,
    INVALIDOBJECTSTATE,
    UNKNOWNREMOTESERVICEERROR,
    UNSUPPORTEDREMOTESTORAGE,
    MISSINGARTIFACTS,
    WORKERERROR,
    POLICYEVALERROR,
    RESOURCENOTFOUND,
    SCANDATAPENDING,
    Unknown(String),
}
impl ErrorCodes {
    pub fn as_str(&self) -> &str {
        match self {
            Self::UNKNOWNERROR => "UNKNOWN_ERROR",
            Self::SCANERROR => "SCAN_ERROR",
            Self::INVALIDRESPONSE => "INVALID_RESPONSE",
            Self::ACCESSDENIED => "ACCESS_DENIED",
            Self::MISSINGCREDENTIALS => "MISSING_CREDENTIALS",
            Self::NOSUCHKEY => "NO_SUCH_KEY",
            Self::NOSUCHBUCKET => "NO_SUCH_BUCKET",
            Self::INVALIDBUCKETNAME => "INVALID_BUCKET_NAME",
            Self::INTERNALERROR => "INTERNAL_ERROR",
            Self::SERVICEUNAVAILABLE => "SERVICE_UNAVAILABLE",
            Self::INVALIDOBJECTSTATE => "INVALID_OBJECT_STATE",
            Self::UNKNOWNREMOTESERVICEERROR => "UNKNOWN_REMOTE_SERVICE_ERROR",
            Self::UNSUPPORTEDREMOTESTORAGE => "UNSUPPORTED_REMOTE_STORAGE",
            Self::MISSINGARTIFACTS => "MISSING_ARTIFACTS",
            Self::WORKERERROR => "WORKER_ERROR",
            Self::POLICYEVALERROR => "POLICY_EVAL_ERROR",
            Self::RESOURCENOTFOUND => "RESOURCE_NOT_FOUND",
            Self::SCANDATAPENDING => "SCAN_DATA_PENDING",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for ErrorCodes {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ErrorCodes {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "UNKNOWN_ERROR" => Self::UNKNOWNERROR,
            "SCAN_ERROR" => Self::SCANERROR,
            "INVALID_RESPONSE" => Self::INVALIDRESPONSE,
            "ACCESS_DENIED" => Self::ACCESSDENIED,
            "MISSING_CREDENTIALS" => Self::MISSINGCREDENTIALS,
            "NO_SUCH_KEY" => Self::NOSUCHKEY,
            "NO_SUCH_BUCKET" => Self::NOSUCHBUCKET,
            "INVALID_BUCKET_NAME" => Self::INVALIDBUCKETNAME,
            "INTERNAL_ERROR" => Self::INTERNALERROR,
            "SERVICE_UNAVAILABLE" => Self::SERVICEUNAVAILABLE,
            "INVALID_OBJECT_STATE" => Self::INVALIDOBJECTSTATE,
            "UNKNOWN_REMOTE_SERVICE_ERROR" => Self::UNKNOWNREMOTESERVICEERROR,
            "UNSUPPORTED_REMOTE_STORAGE" => Self::UNSUPPORTEDREMOTESTORAGE,
            "MISSING_ARTIFACTS" => Self::MISSINGARTIFACTS,
            "WORKER_ERROR" => Self::WORKERERROR,
            "POLICY_EVAL_ERROR" => Self::POLICYEVALERROR,
            "RESOURCE_NOT_FOUND" => Self::RESOURCENOTFOUND,
            "SCAN_DATA_PENDING" => Self::SCANDATAPENDING,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ErrorCodes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ErrorCodes([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_d0be92bf4ee7f127f6c7cdfe`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum EvalOutcome {
    PENDING,
    ALLOWED,
    BLOCKED,
    ERROR,
    Unknown(String),
}
impl EvalOutcome {
    pub fn as_str(&self) -> &str {
        match self {
            Self::PENDING => "PENDING",
            Self::ALLOWED => "ALLOWED",
            Self::BLOCKED => "BLOCKED",
            Self::ERROR => "ERROR",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for EvalOutcome {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for EvalOutcome {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "PENDING" => Self::PENDING,
            "ALLOWED" => Self::ALLOWED,
            "BLOCKED" => Self::BLOCKED,
            "ERROR" => Self::ERROR,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for EvalOutcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EvalOutcome([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_8cfbbb5bf66add983cbd3171`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct EvalSummary {
    #[serde(rename = "rules_failed", default)]
    pub rules_failed: Optional<FiniteNumber>,
    #[serde(rename = "rules_passed", default)]
    pub rules_passed: Optional<FiniteNumber>,
    #[serde(rename = "total_rules", default)]
    pub total_rules: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for EvalSummary {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["rules_failed", "rules_passed", "total_rules"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.rules_failed.is_unset() {
            map.serialize_entry("rules_failed", &self.rules_failed)?;
        }
        if !self.rules_passed.is_unset() {
            map.serialize_entry("rules_passed", &self.rules_passed)?;
        }
        if !self.total_rules.is_unset() {
            map.serialize_entry("total_rules", &self.total_rules)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl EvalSummary {
    pub fn builder() -> EvalSummaryBuilder {
        EvalSummaryBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msd_8cfbbb5bf66add983cbd3171";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct EvalSummaryBuilder {
    rules_failed: Optional<FiniteNumber>,
    rules_passed: Optional<FiniteNumber>,
    total_rules: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl EvalSummaryBuilder {
    pub fn rules_failed(mut self, value: Optional<FiniteNumber>) -> Self {
        self.rules_failed = value;
        self
    }
    pub fn rules_passed(mut self, value: Optional<FiniteNumber>) -> Self {
        self.rules_passed = value;
        self
    }
    pub fn total_rules(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total_rules = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<EvalSummary> {
        Ok(EvalSummary {
            rules_failed: self.rules_failed,
            rules_passed: self.rules_passed,
            total_rules: self.total_rules,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<EvalSummary> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        EvalSummary::parse(value, mode)
    }
}
impl fmt::Debug for EvalSummaryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EvalSummaryBuilder([REDACTED])")
    }
}
impl fmt::Debug for EvalSummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EvalSummary([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_a40e8f9da5f6db1457dfd4e8`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct FileList {
    #[serde(rename = "files")]
    pub files: Vec<FileResponse>,
    #[serde(rename = "pagination")]
    pub pagination: Pagination,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for FileList {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["files", "pagination"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("files", &self.files)?;
        map.serialize_entry("pagination", &self.pagination)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl FileList {
    pub fn builder() -> FileListBuilder {
        FileListBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msd_a40e8f9da5f6db1457dfd4e8";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct FileListBuilder {
    files: Option<Vec<FileResponse>>,
    pagination: Option<Pagination>,
    extensions: Extensions<JsonValue>,
}
impl FileListBuilder {
    pub fn files(mut self, value: Vec<FileResponse>) -> Self {
        self.files = Some(value);
        self
    }
    pub fn pagination(mut self, value: Pagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<FileList> {
        Ok(FileList {
            files: self
                .files
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<FileList> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        FileList::parse(value, mode)
    }
}
impl fmt::Debug for FileListBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FileListBuilder([REDACTED])")
    }
}
impl fmt::Debug for FileList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FileList([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_c214e3431e386a77b9a86b6e`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct FileResponse {
    #[serde(rename = "blob_id", default)]
    pub blob_id: Patch<String>,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "formats", default)]
    pub formats: Patch<Vec<String>>,
    #[serde(rename = "model_version_uuid")]
    pub model_version_uuid: String,
    #[serde(rename = "parent_path")]
    pub parent_path: String,
    #[serde(rename = "path")]
    pub path: String,
    #[serde(rename = "result")]
    pub result: FileScanResult,
    #[serde(rename = "scan_uuid", default)]
    pub scan_uuid: Patch<String>,
    #[serde(rename = "tsg_id")]
    pub tsg_id: String,
    #[serde(rename = "type")]
    pub r#type: FileType,
    #[serde(rename = "updated_at")]
    pub updated_at: String,
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for FileResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "blob_id",
            "created_at",
            "formats",
            "model_version_uuid",
            "parent_path",
            "path",
            "result",
            "scan_uuid",
            "tsg_id",
            "type",
            "updated_at",
            "uuid",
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
        if !self.blob_id.is_unset() {
            map.serialize_entry("blob_id", &self.blob_id)?;
        }
        map.serialize_entry("created_at", &self.created_at)?;
        if !self.formats.is_unset() {
            map.serialize_entry("formats", &self.formats)?;
        }
        map.serialize_entry("model_version_uuid", &self.model_version_uuid)?;
        map.serialize_entry("parent_path", &self.parent_path)?;
        map.serialize_entry("path", &self.path)?;
        map.serialize_entry("result", &self.result)?;
        if !self.scan_uuid.is_unset() {
            map.serialize_entry("scan_uuid", &self.scan_uuid)?;
        }
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("updated_at", &self.updated_at)?;
        map.serialize_entry("uuid", &self.uuid)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl FileResponse {
    pub fn builder() -> FileResponseBuilder {
        FileResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msd_c214e3431e386a77b9a86b6e";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct FileResponseBuilder {
    blob_id: Patch<String>,
    created_at: Option<String>,
    formats: Patch<Vec<String>>,
    model_version_uuid: Option<String>,
    parent_path: Option<String>,
    path: Option<String>,
    result: Option<FileScanResult>,
    scan_uuid: Patch<String>,
    tsg_id: Option<String>,
    r#type: Option<FileType>,
    updated_at: Option<String>,
    uuid: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl FileResponseBuilder {
    pub fn blob_id(mut self, value: Patch<String>) -> Self {
        self.blob_id = value;
        self
    }
    pub fn created_at(mut self, value: String) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn formats(mut self, value: Patch<Vec<String>>) -> Self {
        self.formats = value;
        self
    }
    pub fn model_version_uuid(mut self, value: String) -> Self {
        self.model_version_uuid = Some(value);
        self
    }
    pub fn parent_path(mut self, value: String) -> Self {
        self.parent_path = Some(value);
        self
    }
    pub fn path(mut self, value: String) -> Self {
        self.path = Some(value);
        self
    }
    pub fn result(mut self, value: FileScanResult) -> Self {
        self.result = Some(value);
        self
    }
    pub fn scan_uuid(mut self, value: Patch<String>) -> Self {
        self.scan_uuid = value;
        self
    }
    pub fn tsg_id(mut self, value: String) -> Self {
        self.tsg_id = Some(value);
        self
    }
    pub fn r#type(mut self, value: FileType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn updated_at(mut self, value: String) -> Self {
        self.updated_at = Some(value);
        self
    }
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<FileResponse> {
        Ok(FileResponse {
            blob_id: self.blob_id,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            formats: self.formats,
            model_version_uuid: self
                .model_version_uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            parent_path: self
                .parent_path
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            path: self
                .path
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            result: self
                .result
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            scan_uuid: self.scan_uuid,
            tsg_id: self
                .tsg_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<FileResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        FileResponse::parse(value, mode)
    }
}
impl fmt::Debug for FileResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FileResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for FileResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FileResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_55b84fb48bcf1a9756a62175`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct FileScanData {
    #[serde(rename = "blob_id")]
    pub blob_id: String,
    #[serde(rename = "error_message", default)]
    pub error_message: Patch<String>,
    #[serde(rename = "file_path")]
    pub file_path: String,
    #[serde(rename = "formats", default)]
    pub formats: Patch<Vec<String>>,
    #[serde(rename = "issues_detected", default)]
    pub issues_detected: Patch<Vec<ModelScanIssue>>,
    #[serde(rename = "modelscan_status")]
    pub modelscan_status: ModelScanStatus,
    #[serde(rename = "sha256", default)]
    pub sha256: Patch<String>,
    #[serde(rename = "size_bytes", default)]
    pub size_bytes: Patch<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for FileScanData {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "blob_id",
            "error_message",
            "file_path",
            "formats",
            "issues_detected",
            "modelscan_status",
            "sha256",
            "size_bytes",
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
        map.serialize_entry("blob_id", &self.blob_id)?;
        if !self.error_message.is_unset() {
            map.serialize_entry("error_message", &self.error_message)?;
        }
        map.serialize_entry("file_path", &self.file_path)?;
        if !self.formats.is_unset() {
            map.serialize_entry("formats", &self.formats)?;
        }
        if !self.issues_detected.is_unset() {
            map.serialize_entry("issues_detected", &self.issues_detected)?;
        }
        map.serialize_entry("modelscan_status", &self.modelscan_status)?;
        if !self.sha256.is_unset() {
            map.serialize_entry("sha256", &self.sha256)?;
        }
        if !self.size_bytes.is_unset() {
            map.serialize_entry("size_bytes", &self.size_bytes)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl FileScanData {
    pub fn builder() -> FileScanDataBuilder {
        FileScanDataBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msd_55b84fb48bcf1a9756a62175";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct FileScanDataBuilder {
    blob_id: Option<String>,
    error_message: Patch<String>,
    file_path: Option<String>,
    formats: Patch<Vec<String>>,
    issues_detected: Patch<Vec<ModelScanIssue>>,
    modelscan_status: Option<ModelScanStatus>,
    sha256: Patch<String>,
    size_bytes: Patch<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl FileScanDataBuilder {
    pub fn blob_id(mut self, value: String) -> Self {
        self.blob_id = Some(value);
        self
    }
    pub fn error_message(mut self, value: Patch<String>) -> Self {
        self.error_message = value;
        self
    }
    pub fn file_path(mut self, value: String) -> Self {
        self.file_path = Some(value);
        self
    }
    pub fn formats(mut self, value: Patch<Vec<String>>) -> Self {
        self.formats = value;
        self
    }
    pub fn issues_detected(mut self, value: Patch<Vec<ModelScanIssue>>) -> Self {
        self.issues_detected = value;
        self
    }
    pub fn modelscan_status(mut self, value: ModelScanStatus) -> Self {
        self.modelscan_status = Some(value);
        self
    }
    pub fn sha256(mut self, value: Patch<String>) -> Self {
        self.sha256 = value;
        self
    }
    pub fn size_bytes(mut self, value: Patch<FiniteNumber>) -> Self {
        self.size_bytes = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<FileScanData> {
        Ok(FileScanData {
            blob_id: self
                .blob_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            error_message: self.error_message,
            file_path: self
                .file_path
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            formats: self.formats,
            issues_detected: self.issues_detected,
            modelscan_status: self
                .modelscan_status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            sha256: self.sha256,
            size_bytes: self.size_bytes,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<FileScanData> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        FileScanData::parse(value, mode)
    }
}
impl fmt::Debug for FileScanDataBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FileScanDataBuilder([REDACTED])")
    }
}
impl fmt::Debug for FileScanData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FileScanData([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_a0483d6b8592ff826c23c44f`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum FileScanResult {
    SKIPPED,
    SUCCESS,
    ERROR,
    FAILED,
    Unknown(String),
}
impl FileScanResult {
    pub fn as_str(&self) -> &str {
        match self {
            Self::SKIPPED => "SKIPPED",
            Self::SUCCESS => "SUCCESS",
            Self::ERROR => "ERROR",
            Self::FAILED => "FAILED",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for FileScanResult {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for FileScanResult {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "SKIPPED" => Self::SKIPPED,
            "SUCCESS" => Self::SUCCESS,
            "ERROR" => Self::ERROR,
            "FAILED" => Self::FAILED,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for FileScanResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FileScanResult([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_90688d25c85bfb0d90664829`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum FileType {
    DIRECTORY,
    FILE,
    Unknown(String),
}
impl FileType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::DIRECTORY => "DIRECTORY",
            Self::FILE => "FILE",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for FileType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for FileType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "DIRECTORY" => Self::DIRECTORY,
            "FILE" => Self::FILE,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for FileType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FileType([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_53ac78138530b59e0d1e7acc`. Validate wire constraints with `validation::parse`.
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
    pub const SCHEMA: &'static str = "s_pan5c22_msd_53ac78138530b59e0d1e7acc";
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

/// Native typed contract for vendor schema `s_pan5c22_msd_3f37baa8b33a78d25a08e887`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct Label {
    #[serde(rename = "key")]
    pub key: String,
    #[serde(rename = "value")]
    pub value: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for Label {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["key", "value"];
        if self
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl Label {
    pub fn builder() -> LabelBuilder {
        LabelBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msd_3f37baa8b33a78d25a08e887";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct LabelBuilder {
    key: Option<String>,
    value: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl LabelBuilder {
    pub fn key(mut self, value: String) -> Self {
        self.key = Some(value);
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
    pub fn build(self) -> crate::Result<Label> {
        Ok(Label {
            key: self
                .key
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            value: self
                .value
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<Label> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        Label::parse(value, mode)
    }
}
impl fmt::Debug for LabelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LabelBuilder([REDACTED])")
    }
}
impl fmt::Debug for Label {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Label([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_39e12fdf589cb932dc120975`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct LabelKeyList {
    #[serde(rename = "keys")]
    pub keys: Vec<String>,
    #[serde(rename = "pagination")]
    pub pagination: Pagination,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for LabelKeyList {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["keys", "pagination"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("keys", &self.keys)?;
        map.serialize_entry("pagination", &self.pagination)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl LabelKeyList {
    pub fn builder() -> LabelKeyListBuilder {
        LabelKeyListBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msd_39e12fdf589cb932dc120975";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct LabelKeyListBuilder {
    keys: Option<Vec<String>>,
    pagination: Option<Pagination>,
    extensions: Extensions<JsonValue>,
}
impl LabelKeyListBuilder {
    pub fn keys(mut self, value: Vec<String>) -> Self {
        self.keys = Some(value);
        self
    }
    pub fn pagination(mut self, value: Pagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<LabelKeyList> {
        Ok(LabelKeyList {
            keys: self
                .keys
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<LabelKeyList> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        LabelKeyList::parse(value, mode)
    }
}
impl fmt::Debug for LabelKeyListBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LabelKeyListBuilder([REDACTED])")
    }
}
impl fmt::Debug for LabelKeyList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LabelKeyList([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_6995083c2b1c90c99c639ffb`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct LabelValueList {
    #[serde(rename = "pagination")]
    pub pagination: Pagination,
    #[serde(rename = "values")]
    pub values: Vec<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for LabelValueList {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["pagination", "values"];
        if self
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
        map.serialize_entry("values", &self.values)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl LabelValueList {
    pub fn builder() -> LabelValueListBuilder {
        LabelValueListBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msd_6995083c2b1c90c99c639ffb";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct LabelValueListBuilder {
    pagination: Option<Pagination>,
    values: Option<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl LabelValueListBuilder {
    pub fn pagination(mut self, value: Pagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn values(mut self, value: Vec<String>) -> Self {
        self.values = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<LabelValueList> {
        Ok(LabelValueList {
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            values: self
                .values
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<LabelValueList> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        LabelValueList::parse(value, mode)
    }
}
impl fmt::Debug for LabelValueListBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LabelValueListBuilder([REDACTED])")
    }
}
impl fmt::Debug for LabelValueList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LabelValueList([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_849a0accd0fb1a972448e6e7`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct LabelsCreateRequest {
    #[serde(rename = "labels")]
    pub labels: Vec<Label>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for LabelsCreateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["labels"];
        if self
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl LabelsCreateRequest {
    pub fn builder() -> LabelsCreateRequestBuilder {
        LabelsCreateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msd_849a0accd0fb1a972448e6e7";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct LabelsCreateRequestBuilder {
    labels: Option<Vec<Label>>,
    extensions: Extensions<JsonValue>,
}
impl LabelsCreateRequestBuilder {
    pub fn labels(mut self, value: Vec<Label>) -> Self {
        self.labels = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<LabelsCreateRequest> {
        Ok(LabelsCreateRequest {
            labels: self
                .labels
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<LabelsCreateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        LabelsCreateRequest::parse(value, mode)
    }
}
impl fmt::Debug for LabelsCreateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LabelsCreateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for LabelsCreateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LabelsCreateRequest([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_99509f5c871aece37af452b5`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct LabelsResponse(TypedMap<JsonValue>);
impl LabelsResponse {
    pub fn new(value: TypedMap<JsonValue>) -> Self {
        Self(value)
    }
    pub fn as_inner(&self) -> &TypedMap<JsonValue> {
        &self.0
    }
    pub fn into_inner(self) -> TypedMap<JsonValue> {
        self.0
    }
}
impl fmt::Debug for LabelsResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LabelsResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_00e15899ebd62421ae15751c`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ModelList {
    #[serde(rename = "models")]
    pub models: Vec<ModelResponse>,
    #[serde(rename = "pagination")]
    pub pagination: Pagination,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ModelList {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["models", "pagination"];
        if self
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
        map.serialize_entry("pagination", &self.pagination)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ModelList {
    pub fn builder() -> ModelListBuilder {
        ModelListBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msd_00e15899ebd62421ae15751c";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ModelListBuilder {
    models: Option<Vec<ModelResponse>>,
    pagination: Option<Pagination>,
    extensions: Extensions<JsonValue>,
}
impl ModelListBuilder {
    pub fn models(mut self, value: Vec<ModelResponse>) -> Self {
        self.models = Some(value);
        self
    }
    pub fn pagination(mut self, value: Pagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ModelList> {
        Ok(ModelList {
            models: self
                .models
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ModelList> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ModelList::parse(value, mode)
    }
}
impl fmt::Debug for ModelListBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelListBuilder([REDACTED])")
    }
}
impl fmt::Debug for ModelList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelList([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_b045a91fa6cc5635370017ec`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ModelResponse {
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "latest_version_fingerprint", default)]
    pub latest_version_fingerprint: Patch<String>,
    #[serde(rename = "latest_version_formats", default)]
    pub latest_version_formats: Patch<Vec<String>>,
    #[serde(rename = "latest_version_hf_commit_sha", default)]
    pub latest_version_hf_commit_sha: Patch<String>,
    #[serde(rename = "latest_version_outcome", default)]
    pub latest_version_outcome: Patch<EvalOutcome>,
    #[serde(rename = "latest_version_revision", default)]
    pub latest_version_revision: Patch<String>,
    #[serde(rename = "latest_version_scan_time", default)]
    pub latest_version_scan_time: Patch<String>,
    #[serde(rename = "latest_version_source_types", default)]
    pub latest_version_source_types: Patch<Vec<SourceType>>,
    #[serde(rename = "latest_version_uuid", default)]
    pub latest_version_uuid: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "tsg_id")]
    pub tsg_id: String,
    #[serde(rename = "updated_at")]
    pub updated_at: String,
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ModelResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "created_at",
            "latest_version_fingerprint",
            "latest_version_formats",
            "latest_version_hf_commit_sha",
            "latest_version_outcome",
            "latest_version_revision",
            "latest_version_scan_time",
            "latest_version_source_types",
            "latest_version_uuid",
            "name",
            "tsg_id",
            "updated_at",
            "uuid",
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
        if !self.latest_version_fingerprint.is_unset() {
            map.serialize_entry(
                "latest_version_fingerprint",
                &self.latest_version_fingerprint,
            )?;
        }
        if !self.latest_version_formats.is_unset() {
            map.serialize_entry("latest_version_formats", &self.latest_version_formats)?;
        }
        if !self.latest_version_hf_commit_sha.is_unset() {
            map.serialize_entry(
                "latest_version_hf_commit_sha",
                &self.latest_version_hf_commit_sha,
            )?;
        }
        if !self.latest_version_outcome.is_unset() {
            map.serialize_entry("latest_version_outcome", &self.latest_version_outcome)?;
        }
        if !self.latest_version_revision.is_unset() {
            map.serialize_entry("latest_version_revision", &self.latest_version_revision)?;
        }
        if !self.latest_version_scan_time.is_unset() {
            map.serialize_entry("latest_version_scan_time", &self.latest_version_scan_time)?;
        }
        if !self.latest_version_source_types.is_unset() {
            map.serialize_entry(
                "latest_version_source_types",
                &self.latest_version_source_types,
            )?;
        }
        if !self.latest_version_uuid.is_unset() {
            map.serialize_entry("latest_version_uuid", &self.latest_version_uuid)?;
        }
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("updated_at", &self.updated_at)?;
        map.serialize_entry("uuid", &self.uuid)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ModelResponse {
    pub fn builder() -> ModelResponseBuilder {
        ModelResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msd_b045a91fa6cc5635370017ec";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ModelResponseBuilder {
    created_at: Option<String>,
    latest_version_fingerprint: Patch<String>,
    latest_version_formats: Patch<Vec<String>>,
    latest_version_hf_commit_sha: Patch<String>,
    latest_version_outcome: Patch<EvalOutcome>,
    latest_version_revision: Patch<String>,
    latest_version_scan_time: Patch<String>,
    latest_version_source_types: Patch<Vec<SourceType>>,
    latest_version_uuid: Patch<String>,
    name: Option<String>,
    tsg_id: Option<String>,
    updated_at: Option<String>,
    uuid: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl ModelResponseBuilder {
    pub fn created_at(mut self, value: String) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn latest_version_fingerprint(mut self, value: Patch<String>) -> Self {
        self.latest_version_fingerprint = value;
        self
    }
    pub fn latest_version_formats(mut self, value: Patch<Vec<String>>) -> Self {
        self.latest_version_formats = value;
        self
    }
    pub fn latest_version_hf_commit_sha(mut self, value: Patch<String>) -> Self {
        self.latest_version_hf_commit_sha = value;
        self
    }
    pub fn latest_version_outcome(mut self, value: Patch<EvalOutcome>) -> Self {
        self.latest_version_outcome = value;
        self
    }
    pub fn latest_version_revision(mut self, value: Patch<String>) -> Self {
        self.latest_version_revision = value;
        self
    }
    pub fn latest_version_scan_time(mut self, value: Patch<String>) -> Self {
        self.latest_version_scan_time = value;
        self
    }
    pub fn latest_version_source_types(mut self, value: Patch<Vec<SourceType>>) -> Self {
        self.latest_version_source_types = value;
        self
    }
    pub fn latest_version_uuid(mut self, value: Patch<String>) -> Self {
        self.latest_version_uuid = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn tsg_id(mut self, value: String) -> Self {
        self.tsg_id = Some(value);
        self
    }
    pub fn updated_at(mut self, value: String) -> Self {
        self.updated_at = Some(value);
        self
    }
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ModelResponse> {
        Ok(ModelResponse {
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            latest_version_fingerprint: self.latest_version_fingerprint,
            latest_version_formats: self.latest_version_formats,
            latest_version_hf_commit_sha: self.latest_version_hf_commit_sha,
            latest_version_outcome: self.latest_version_outcome,
            latest_version_revision: self.latest_version_revision,
            latest_version_scan_time: self.latest_version_scan_time,
            latest_version_source_types: self.latest_version_source_types,
            latest_version_uuid: self.latest_version_uuid,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tsg_id: self
                .tsg_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ModelResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ModelResponse::parse(value, mode)
    }
}
impl fmt::Debug for ModelResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ModelResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_404dd9029f70099a4bbcd951`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ModelScanIssue {
    #[serde(rename = "description")]
    pub description: String,
    #[serde(rename = "module", default)]
    pub module: Patch<String>,
    #[serde(rename = "operator", default)]
    pub operator: Patch<String>,
    #[serde(rename = "source")]
    pub source: String,
    #[serde(rename = "threat", default)]
    pub threat: Patch<ThreatCategory>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ModelScanIssue {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["description", "module", "operator", "source", "threat"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("description", &self.description)?;
        if !self.module.is_unset() {
            map.serialize_entry("module", &self.module)?;
        }
        if !self.operator.is_unset() {
            map.serialize_entry("operator", &self.operator)?;
        }
        map.serialize_entry("source", &self.source)?;
        if !self.threat.is_unset() {
            map.serialize_entry("threat", &self.threat)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ModelScanIssue {
    pub fn builder() -> ModelScanIssueBuilder {
        ModelScanIssueBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msd_404dd9029f70099a4bbcd951";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ModelScanIssueBuilder {
    description: Option<String>,
    module: Patch<String>,
    operator: Patch<String>,
    source: Option<String>,
    threat: Patch<ThreatCategory>,
    extensions: Extensions<JsonValue>,
}
impl ModelScanIssueBuilder {
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    pub fn module(mut self, value: Patch<String>) -> Self {
        self.module = value;
        self
    }
    pub fn operator(mut self, value: Patch<String>) -> Self {
        self.operator = value;
        self
    }
    pub fn source(mut self, value: String) -> Self {
        self.source = Some(value);
        self
    }
    pub fn threat(mut self, value: Patch<ThreatCategory>) -> Self {
        self.threat = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ModelScanIssue> {
        Ok(ModelScanIssue {
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            module: self.module,
            operator: self.operator,
            source: self
                .source
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            threat: self.threat,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ModelScanIssue> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ModelScanIssue::parse(value, mode)
    }
}
impl fmt::Debug for ModelScanIssueBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelScanIssueBuilder([REDACTED])")
    }
}
impl fmt::Debug for ModelScanIssue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelScanIssue([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_b2d7aea83987646a5202a0d3`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ModelScanStatus {
    SCANNED,
    SKIPPED,
    ERROR,
    Unknown(String),
}
impl ModelScanStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::SCANNED => "SCANNED",
            Self::SKIPPED => "SKIPPED",
            Self::ERROR => "ERROR",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for ModelScanStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ModelScanStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "SCANNED" => Self::SCANNED,
            "SKIPPED" => Self::SKIPPED,
            "ERROR" => Self::ERROR,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ModelScanStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelScanStatus([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_b1bd06541082f9312a9e59c6`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ModelVersionList {
    #[serde(rename = "model_versions")]
    pub model_versions: Vec<ModelVersionResponse>,
    #[serde(rename = "pagination")]
    pub pagination: Pagination,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ModelVersionList {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["model_versions", "pagination"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("model_versions", &self.model_versions)?;
        map.serialize_entry("pagination", &self.pagination)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ModelVersionList {
    pub fn builder() -> ModelVersionListBuilder {
        ModelVersionListBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msd_b1bd06541082f9312a9e59c6";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ModelVersionListBuilder {
    model_versions: Option<Vec<ModelVersionResponse>>,
    pagination: Option<Pagination>,
    extensions: Extensions<JsonValue>,
}
impl ModelVersionListBuilder {
    pub fn model_versions(mut self, value: Vec<ModelVersionResponse>) -> Self {
        self.model_versions = Some(value);
        self
    }
    pub fn pagination(mut self, value: Pagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ModelVersionList> {
        Ok(ModelVersionList {
            model_versions: self
                .model_versions
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ModelVersionList> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ModelVersionList::parse(value, mode)
    }
}
impl fmt::Debug for ModelVersionListBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelVersionListBuilder([REDACTED])")
    }
}
impl fmt::Debug for ModelVersionList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelVersionList([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_eb8fa338a8ca0afdee56c820`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ModelVersionResponse {
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "file_count", default)]
    pub file_count: Patch<FiniteNumber>,
    #[serde(rename = "fingerprint", default)]
    pub fingerprint: Patch<String>,
    #[serde(rename = "hf_commit_authors", default)]
    pub hf_commit_authors: Patch<Vec<String>>,
    #[serde(rename = "hf_commit_sha", default)]
    pub hf_commit_sha: Patch<String>,
    #[serde(rename = "hf_commit_title", default)]
    pub hf_commit_title: Patch<String>,
    #[serde(rename = "hf_model_name", default)]
    pub hf_model_name: Patch<String>,
    #[serde(rename = "hf_organization", default)]
    pub hf_organization: Patch<String>,
    #[serde(rename = "last_eval_outcome", default)]
    pub last_eval_outcome: Patch<EvalOutcome>,
    #[serde(rename = "last_eval_summary", default)]
    pub last_eval_summary: Patch<EvalSummary>,
    #[serde(rename = "latest_scan_time", default)]
    pub latest_scan_time: Patch<String>,
    #[serde(rename = "license", default)]
    pub license: Patch<String>,
    #[serde(rename = "model_formats", default)]
    pub model_formats: Patch<Vec<String>>,
    #[serde(rename = "model_uuid")]
    pub model_uuid: String,
    #[serde(rename = "revision")]
    pub revision: String,
    #[serde(rename = "source_types", default)]
    pub source_types: Patch<Vec<SourceType>>,
    #[serde(rename = "tsg_id")]
    pub tsg_id: String,
    #[serde(rename = "updated_at")]
    pub updated_at: String,
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ModelVersionResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "created_at",
            "file_count",
            "fingerprint",
            "hf_commit_authors",
            "hf_commit_sha",
            "hf_commit_title",
            "hf_model_name",
            "hf_organization",
            "last_eval_outcome",
            "last_eval_summary",
            "latest_scan_time",
            "license",
            "model_formats",
            "model_uuid",
            "revision",
            "source_types",
            "tsg_id",
            "updated_at",
            "uuid",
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
        if !self.file_count.is_unset() {
            map.serialize_entry("file_count", &self.file_count)?;
        }
        if !self.fingerprint.is_unset() {
            map.serialize_entry("fingerprint", &self.fingerprint)?;
        }
        if !self.hf_commit_authors.is_unset() {
            map.serialize_entry("hf_commit_authors", &self.hf_commit_authors)?;
        }
        if !self.hf_commit_sha.is_unset() {
            map.serialize_entry("hf_commit_sha", &self.hf_commit_sha)?;
        }
        if !self.hf_commit_title.is_unset() {
            map.serialize_entry("hf_commit_title", &self.hf_commit_title)?;
        }
        if !self.hf_model_name.is_unset() {
            map.serialize_entry("hf_model_name", &self.hf_model_name)?;
        }
        if !self.hf_organization.is_unset() {
            map.serialize_entry("hf_organization", &self.hf_organization)?;
        }
        if !self.last_eval_outcome.is_unset() {
            map.serialize_entry("last_eval_outcome", &self.last_eval_outcome)?;
        }
        if !self.last_eval_summary.is_unset() {
            map.serialize_entry("last_eval_summary", &self.last_eval_summary)?;
        }
        if !self.latest_scan_time.is_unset() {
            map.serialize_entry("latest_scan_time", &self.latest_scan_time)?;
        }
        if !self.license.is_unset() {
            map.serialize_entry("license", &self.license)?;
        }
        if !self.model_formats.is_unset() {
            map.serialize_entry("model_formats", &self.model_formats)?;
        }
        map.serialize_entry("model_uuid", &self.model_uuid)?;
        map.serialize_entry("revision", &self.revision)?;
        if !self.source_types.is_unset() {
            map.serialize_entry("source_types", &self.source_types)?;
        }
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("updated_at", &self.updated_at)?;
        map.serialize_entry("uuid", &self.uuid)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ModelVersionResponse {
    pub fn builder() -> ModelVersionResponseBuilder {
        ModelVersionResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msd_eb8fa338a8ca0afdee56c820";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ModelVersionResponseBuilder {
    created_at: Option<String>,
    file_count: Patch<FiniteNumber>,
    fingerprint: Patch<String>,
    hf_commit_authors: Patch<Vec<String>>,
    hf_commit_sha: Patch<String>,
    hf_commit_title: Patch<String>,
    hf_model_name: Patch<String>,
    hf_organization: Patch<String>,
    last_eval_outcome: Patch<EvalOutcome>,
    last_eval_summary: Patch<EvalSummary>,
    latest_scan_time: Patch<String>,
    license: Patch<String>,
    model_formats: Patch<Vec<String>>,
    model_uuid: Option<String>,
    revision: Option<String>,
    source_types: Patch<Vec<SourceType>>,
    tsg_id: Option<String>,
    updated_at: Option<String>,
    uuid: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl ModelVersionResponseBuilder {
    pub fn created_at(mut self, value: String) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn file_count(mut self, value: Patch<FiniteNumber>) -> Self {
        self.file_count = value;
        self
    }
    pub fn fingerprint(mut self, value: Patch<String>) -> Self {
        self.fingerprint = value;
        self
    }
    pub fn hf_commit_authors(mut self, value: Patch<Vec<String>>) -> Self {
        self.hf_commit_authors = value;
        self
    }
    pub fn hf_commit_sha(mut self, value: Patch<String>) -> Self {
        self.hf_commit_sha = value;
        self
    }
    pub fn hf_commit_title(mut self, value: Patch<String>) -> Self {
        self.hf_commit_title = value;
        self
    }
    pub fn hf_model_name(mut self, value: Patch<String>) -> Self {
        self.hf_model_name = value;
        self
    }
    pub fn hf_organization(mut self, value: Patch<String>) -> Self {
        self.hf_organization = value;
        self
    }
    pub fn last_eval_outcome(mut self, value: Patch<EvalOutcome>) -> Self {
        self.last_eval_outcome = value;
        self
    }
    pub fn last_eval_summary(mut self, value: Patch<EvalSummary>) -> Self {
        self.last_eval_summary = value;
        self
    }
    pub fn latest_scan_time(mut self, value: Patch<String>) -> Self {
        self.latest_scan_time = value;
        self
    }
    pub fn license(mut self, value: Patch<String>) -> Self {
        self.license = value;
        self
    }
    pub fn model_formats(mut self, value: Patch<Vec<String>>) -> Self {
        self.model_formats = value;
        self
    }
    pub fn model_uuid(mut self, value: String) -> Self {
        self.model_uuid = Some(value);
        self
    }
    pub fn revision(mut self, value: String) -> Self {
        self.revision = Some(value);
        self
    }
    pub fn source_types(mut self, value: Patch<Vec<SourceType>>) -> Self {
        self.source_types = value;
        self
    }
    pub fn tsg_id(mut self, value: String) -> Self {
        self.tsg_id = Some(value);
        self
    }
    pub fn updated_at(mut self, value: String) -> Self {
        self.updated_at = Some(value);
        self
    }
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ModelVersionResponse> {
        Ok(ModelVersionResponse {
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            file_count: self.file_count,
            fingerprint: self.fingerprint,
            hf_commit_authors: self.hf_commit_authors,
            hf_commit_sha: self.hf_commit_sha,
            hf_commit_title: self.hf_commit_title,
            hf_model_name: self.hf_model_name,
            hf_organization: self.hf_organization,
            last_eval_outcome: self.last_eval_outcome,
            last_eval_summary: self.last_eval_summary,
            latest_scan_time: self.latest_scan_time,
            license: self.license,
            model_formats: self.model_formats,
            model_uuid: self
                .model_uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            revision: self
                .revision
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            source_types: self.source_types,
            tsg_id: self
                .tsg_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ModelVersionResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ModelVersionResponse::parse(value, mode)
    }
}
impl fmt::Debug for ModelVersionResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelVersionResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ModelVersionResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelVersionResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_c93ba97d3da3b05bb17c1a67`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct Pagination {
    #[serde(rename = "total_items", default)]
    pub total_items: Patch<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for Pagination {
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
impl Pagination {
    pub fn builder() -> PaginationBuilder {
        PaginationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msd_c93ba97d3da3b05bb17c1a67";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PaginationBuilder {
    total_items: Patch<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl PaginationBuilder {
    pub fn total_items(mut self, value: Patch<FiniteNumber>) -> Self {
        self.total_items = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<Pagination> {
        Ok(Pagination {
            total_items: self.total_items,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<Pagination> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        Pagination::parse(value, mode)
    }
}
impl fmt::Debug for PaginationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PaginationBuilder([REDACTED])")
    }
}
impl fmt::Debug for Pagination {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Pagination([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_89e00e0665a705dea7804a62`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RuleEvaluationList {
    #[serde(rename = "evaluations")]
    pub evaluations: Vec<RuleEvaluationResponse>,
    #[serde(rename = "pagination")]
    pub pagination: Pagination,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RuleEvaluationList {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["evaluations", "pagination"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("evaluations", &self.evaluations)?;
        map.serialize_entry("pagination", &self.pagination)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RuleEvaluationList {
    pub fn builder() -> RuleEvaluationListBuilder {
        RuleEvaluationListBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msd_89e00e0665a705dea7804a62";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct RuleEvaluationListBuilder {
    evaluations: Option<Vec<RuleEvaluationResponse>>,
    pagination: Option<Pagination>,
    extensions: Extensions<JsonValue>,
}
impl RuleEvaluationListBuilder {
    pub fn evaluations(mut self, value: Vec<RuleEvaluationResponse>) -> Self {
        self.evaluations = Some(value);
        self
    }
    pub fn pagination(mut self, value: Pagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RuleEvaluationList> {
        Ok(RuleEvaluationList {
            evaluations: self
                .evaluations
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<RuleEvaluationList> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        RuleEvaluationList::parse(value, mode)
    }
}
impl fmt::Debug for RuleEvaluationListBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleEvaluationListBuilder([REDACTED])")
    }
}
impl fmt::Debug for RuleEvaluationList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleEvaluationList([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_8cd7a68b1d400a95bed65486`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RuleEvaluationResponse {
    #[serde(rename = "analysis_type", default)]
    pub analysis_type: Optional<AnalysisType>,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "result")]
    pub result: RuleEvaluationResult,
    #[serde(rename = "rule_description")]
    pub rule_description: String,
    #[serde(rename = "rule_instance_state")]
    pub rule_instance_state: RuleState,
    #[serde(rename = "rule_instance_uuid")]
    pub rule_instance_uuid: String,
    #[serde(rename = "rule_name")]
    pub rule_name: String,
    #[serde(rename = "rule_origin", default)]
    pub rule_origin: Optional<RuleOrigin>,
    #[serde(rename = "scan_uuid")]
    pub scan_uuid: String,
    #[serde(rename = "tsg_id")]
    pub tsg_id: String,
    #[serde(rename = "updated_at")]
    pub updated_at: String,
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(rename = "violation_count")]
    pub violation_count: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RuleEvaluationResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "analysis_type",
            "created_at",
            "result",
            "rule_description",
            "rule_instance_state",
            "rule_instance_uuid",
            "rule_name",
            "rule_origin",
            "scan_uuid",
            "tsg_id",
            "updated_at",
            "uuid",
            "violation_count",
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
        if !self.analysis_type.is_unset() {
            map.serialize_entry("analysis_type", &self.analysis_type)?;
        }
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("result", &self.result)?;
        map.serialize_entry("rule_description", &self.rule_description)?;
        map.serialize_entry("rule_instance_state", &self.rule_instance_state)?;
        map.serialize_entry("rule_instance_uuid", &self.rule_instance_uuid)?;
        map.serialize_entry("rule_name", &self.rule_name)?;
        if !self.rule_origin.is_unset() {
            map.serialize_entry("rule_origin", &self.rule_origin)?;
        }
        map.serialize_entry("scan_uuid", &self.scan_uuid)?;
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("updated_at", &self.updated_at)?;
        map.serialize_entry("uuid", &self.uuid)?;
        map.serialize_entry("violation_count", &self.violation_count)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RuleEvaluationResponse {
    pub fn builder() -> RuleEvaluationResponseBuilder {
        RuleEvaluationResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msd_8cd7a68b1d400a95bed65486";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct RuleEvaluationResponseBuilder {
    analysis_type: Optional<AnalysisType>,
    created_at: Option<String>,
    result: Option<RuleEvaluationResult>,
    rule_description: Option<String>,
    rule_instance_state: Option<RuleState>,
    rule_instance_uuid: Option<String>,
    rule_name: Option<String>,
    rule_origin: Optional<RuleOrigin>,
    scan_uuid: Option<String>,
    tsg_id: Option<String>,
    updated_at: Option<String>,
    uuid: Option<String>,
    violation_count: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl RuleEvaluationResponseBuilder {
    pub fn analysis_type(mut self, value: Optional<AnalysisType>) -> Self {
        self.analysis_type = value;
        self
    }
    pub fn created_at(mut self, value: String) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn result(mut self, value: RuleEvaluationResult) -> Self {
        self.result = Some(value);
        self
    }
    pub fn rule_description(mut self, value: String) -> Self {
        self.rule_description = Some(value);
        self
    }
    pub fn rule_instance_state(mut self, value: RuleState) -> Self {
        self.rule_instance_state = Some(value);
        self
    }
    pub fn rule_instance_uuid(mut self, value: String) -> Self {
        self.rule_instance_uuid = Some(value);
        self
    }
    pub fn rule_name(mut self, value: String) -> Self {
        self.rule_name = Some(value);
        self
    }
    pub fn rule_origin(mut self, value: Optional<RuleOrigin>) -> Self {
        self.rule_origin = value;
        self
    }
    pub fn scan_uuid(mut self, value: String) -> Self {
        self.scan_uuid = Some(value);
        self
    }
    pub fn tsg_id(mut self, value: String) -> Self {
        self.tsg_id = Some(value);
        self
    }
    pub fn updated_at(mut self, value: String) -> Self {
        self.updated_at = Some(value);
        self
    }
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
        self
    }
    pub fn violation_count(mut self, value: FiniteNumber) -> Self {
        self.violation_count = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RuleEvaluationResponse> {
        Ok(RuleEvaluationResponse {
            analysis_type: self.analysis_type,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            result: self
                .result
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rule_description: self
                .rule_description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rule_instance_state: self
                .rule_instance_state
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rule_instance_uuid: self
                .rule_instance_uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rule_name: self
                .rule_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rule_origin: self.rule_origin,
            scan_uuid: self
                .scan_uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tsg_id: self
                .tsg_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            violation_count: self
                .violation_count
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<RuleEvaluationResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        RuleEvaluationResponse::parse(value, mode)
    }
}
impl fmt::Debug for RuleEvaluationResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleEvaluationResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for RuleEvaluationResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleEvaluationResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_750e81caae9d56d9ef93f13c`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RuleEvaluationResult {
    PASSED,
    FAILED,
    ERROR,
    SKIPPED,
    Unknown(String),
}
impl RuleEvaluationResult {
    pub fn as_str(&self) -> &str {
        match self {
            Self::PASSED => "PASSED",
            Self::FAILED => "FAILED",
            Self::ERROR => "ERROR",
            Self::SKIPPED => "SKIPPED",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for RuleEvaluationResult {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for RuleEvaluationResult {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "PASSED" => Self::PASSED,
            "FAILED" => Self::FAILED,
            "ERROR" => Self::ERROR,
            "SKIPPED" => Self::SKIPPED,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for RuleEvaluationResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleEvaluationResult([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_95deec7ab30d04648e91137d`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RuleOrigin {
    PANWMANAGED,
    CUSTOM,
    Unknown(String),
}
impl RuleOrigin {
    pub fn as_str(&self) -> &str {
        match self {
            Self::PANWMANAGED => "PANW_MANAGED",
            Self::CUSTOM => "CUSTOM",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for RuleOrigin {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for RuleOrigin {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "PANW_MANAGED" => Self::PANWMANAGED,
            "CUSTOM" => Self::CUSTOM,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for RuleOrigin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleOrigin([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_31e79f845ca02428876846fc`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RuleState {
    DISABLED,
    ALLOWING,
    BLOCKING,
    Unknown(String),
}
impl RuleState {
    pub fn as_str(&self) -> &str {
        match self {
            Self::DISABLED => "DISABLED",
            Self::ALLOWING => "ALLOWING",
            Self::BLOCKING => "BLOCKING",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for RuleState {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for RuleState {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "DISABLED" => Self::DISABLED,
            "ALLOWING" => Self::ALLOWING,
            "BLOCKING" => Self::BLOCKING,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for RuleState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleState([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_84a741df95866783fd9f4db1`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ScanBaseResponse {
    #[serde(rename = "channel")]
    pub channel: Nullable<Channel>,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "created_by", default)]
    pub created_by: Patch<String>,
    #[serde(rename = "enabled_rule_count_snapshot", default)]
    pub enabled_rule_count_snapshot: Patch<FiniteNumber>,
    #[serde(rename = "error_code", default)]
    pub error_code: Patch<ErrorCodes>,
    #[serde(rename = "error_message", default)]
    pub error_message: Patch<String>,
    #[serde(rename = "eval_outcome")]
    pub eval_outcome: EvalOutcome,
    #[serde(rename = "eval_summary", default)]
    pub eval_summary: Patch<EvalSummary>,
    #[serde(rename = "labels", default)]
    pub labels: Optional<Vec<Label>>,
    #[serde(rename = "model_formats", default)]
    pub model_formats: Patch<Vec<String>>,
    #[serde(rename = "model_uri")]
    pub model_uri: String,
    #[serde(rename = "model_uuid", default)]
    pub model_uuid: Patch<String>,
    #[serde(rename = "model_version_uuid", default)]
    pub model_version_uuid: Patch<String>,
    #[serde(rename = "owner")]
    pub owner: String,
    #[serde(rename = "scan_origin")]
    pub scan_origin: ScanOrigin,
    #[serde(rename = "scanner_version", default)]
    pub scanner_version: Patch<String>,
    #[serde(rename = "sdk_version", default)]
    pub sdk_version: Patch<String>,
    #[serde(rename = "security_group_name")]
    pub security_group_name: String,
    #[serde(rename = "security_group_uuid")]
    pub security_group_uuid: String,
    #[serde(rename = "source_type")]
    pub source_type: SourceType,
    #[serde(rename = "supply_chain_security_group_name", default)]
    pub supply_chain_security_group_name: Patch<String>,
    #[serde(rename = "supply_chain_security_group_uuid", default)]
    pub supply_chain_security_group_uuid: Patch<String>,
    #[serde(rename = "time_started", default)]
    pub time_started: Patch<String>,
    #[serde(rename = "total_files_scanned", default)]
    pub total_files_scanned: Patch<FiniteNumber>,
    #[serde(rename = "total_files_skipped", default)]
    pub total_files_skipped: Patch<FiniteNumber>,
    #[serde(rename = "tsg_id")]
    pub tsg_id: String,
    #[serde(rename = "updated_at")]
    pub updated_at: String,
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ScanBaseResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "channel",
            "created_at",
            "created_by",
            "enabled_rule_count_snapshot",
            "error_code",
            "error_message",
            "eval_outcome",
            "eval_summary",
            "labels",
            "model_formats",
            "model_uri",
            "model_uuid",
            "model_version_uuid",
            "owner",
            "scan_origin",
            "scanner_version",
            "sdk_version",
            "security_group_name",
            "security_group_uuid",
            "source_type",
            "supply_chain_security_group_name",
            "supply_chain_security_group_uuid",
            "time_started",
            "total_files_scanned",
            "total_files_skipped",
            "tsg_id",
            "updated_at",
            "uuid",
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
        map.serialize_entry("channel", &self.channel)?;
        map.serialize_entry("created_at", &self.created_at)?;
        if !self.created_by.is_unset() {
            map.serialize_entry("created_by", &self.created_by)?;
        }
        if !self.enabled_rule_count_snapshot.is_unset() {
            map.serialize_entry(
                "enabled_rule_count_snapshot",
                &self.enabled_rule_count_snapshot,
            )?;
        }
        if !self.error_code.is_unset() {
            map.serialize_entry("error_code", &self.error_code)?;
        }
        if !self.error_message.is_unset() {
            map.serialize_entry("error_message", &self.error_message)?;
        }
        map.serialize_entry("eval_outcome", &self.eval_outcome)?;
        if !self.eval_summary.is_unset() {
            map.serialize_entry("eval_summary", &self.eval_summary)?;
        }
        if !self.labels.is_unset() {
            map.serialize_entry("labels", &self.labels)?;
        }
        if !self.model_formats.is_unset() {
            map.serialize_entry("model_formats", &self.model_formats)?;
        }
        map.serialize_entry("model_uri", &self.model_uri)?;
        if !self.model_uuid.is_unset() {
            map.serialize_entry("model_uuid", &self.model_uuid)?;
        }
        if !self.model_version_uuid.is_unset() {
            map.serialize_entry("model_version_uuid", &self.model_version_uuid)?;
        }
        map.serialize_entry("owner", &self.owner)?;
        map.serialize_entry("scan_origin", &self.scan_origin)?;
        if !self.scanner_version.is_unset() {
            map.serialize_entry("scanner_version", &self.scanner_version)?;
        }
        if !self.sdk_version.is_unset() {
            map.serialize_entry("sdk_version", &self.sdk_version)?;
        }
        map.serialize_entry("security_group_name", &self.security_group_name)?;
        map.serialize_entry("security_group_uuid", &self.security_group_uuid)?;
        map.serialize_entry("source_type", &self.source_type)?;
        if !self.supply_chain_security_group_name.is_unset() {
            map.serialize_entry(
                "supply_chain_security_group_name",
                &self.supply_chain_security_group_name,
            )?;
        }
        if !self.supply_chain_security_group_uuid.is_unset() {
            map.serialize_entry(
                "supply_chain_security_group_uuid",
                &self.supply_chain_security_group_uuid,
            )?;
        }
        if !self.time_started.is_unset() {
            map.serialize_entry("time_started", &self.time_started)?;
        }
        if !self.total_files_scanned.is_unset() {
            map.serialize_entry("total_files_scanned", &self.total_files_scanned)?;
        }
        if !self.total_files_skipped.is_unset() {
            map.serialize_entry("total_files_skipped", &self.total_files_skipped)?;
        }
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("updated_at", &self.updated_at)?;
        map.serialize_entry("uuid", &self.uuid)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ScanBaseResponse {
    pub fn builder() -> ScanBaseResponseBuilder {
        ScanBaseResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msd_84a741df95866783fd9f4db1";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ScanBaseResponseBuilder {
    channel: Option<Nullable<Channel>>,
    created_at: Option<String>,
    created_by: Patch<String>,
    enabled_rule_count_snapshot: Patch<FiniteNumber>,
    error_code: Patch<ErrorCodes>,
    error_message: Patch<String>,
    eval_outcome: Option<EvalOutcome>,
    eval_summary: Patch<EvalSummary>,
    labels: Optional<Vec<Label>>,
    model_formats: Patch<Vec<String>>,
    model_uri: Option<String>,
    model_uuid: Patch<String>,
    model_version_uuid: Patch<String>,
    owner: Option<String>,
    scan_origin: Option<ScanOrigin>,
    scanner_version: Patch<String>,
    sdk_version: Patch<String>,
    security_group_name: Option<String>,
    security_group_uuid: Option<String>,
    source_type: Option<SourceType>,
    supply_chain_security_group_name: Patch<String>,
    supply_chain_security_group_uuid: Patch<String>,
    time_started: Patch<String>,
    total_files_scanned: Patch<FiniteNumber>,
    total_files_skipped: Patch<FiniteNumber>,
    tsg_id: Option<String>,
    updated_at: Option<String>,
    uuid: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl ScanBaseResponseBuilder {
    pub fn channel(mut self, value: Nullable<Channel>) -> Self {
        self.channel = Some(value);
        self
    }
    pub fn created_at(mut self, value: String) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn created_by(mut self, value: Patch<String>) -> Self {
        self.created_by = value;
        self
    }
    pub fn enabled_rule_count_snapshot(mut self, value: Patch<FiniteNumber>) -> Self {
        self.enabled_rule_count_snapshot = value;
        self
    }
    pub fn error_code(mut self, value: Patch<ErrorCodes>) -> Self {
        self.error_code = value;
        self
    }
    pub fn error_message(mut self, value: Patch<String>) -> Self {
        self.error_message = value;
        self
    }
    pub fn eval_outcome(mut self, value: EvalOutcome) -> Self {
        self.eval_outcome = Some(value);
        self
    }
    pub fn eval_summary(mut self, value: Patch<EvalSummary>) -> Self {
        self.eval_summary = value;
        self
    }
    pub fn labels(mut self, value: Optional<Vec<Label>>) -> Self {
        self.labels = value;
        self
    }
    pub fn model_formats(mut self, value: Patch<Vec<String>>) -> Self {
        self.model_formats = value;
        self
    }
    pub fn model_uri(mut self, value: String) -> Self {
        self.model_uri = Some(value);
        self
    }
    pub fn model_uuid(mut self, value: Patch<String>) -> Self {
        self.model_uuid = value;
        self
    }
    pub fn model_version_uuid(mut self, value: Patch<String>) -> Self {
        self.model_version_uuid = value;
        self
    }
    pub fn owner(mut self, value: String) -> Self {
        self.owner = Some(value);
        self
    }
    pub fn scan_origin(mut self, value: ScanOrigin) -> Self {
        self.scan_origin = Some(value);
        self
    }
    pub fn scanner_version(mut self, value: Patch<String>) -> Self {
        self.scanner_version = value;
        self
    }
    pub fn sdk_version(mut self, value: Patch<String>) -> Self {
        self.sdk_version = value;
        self
    }
    pub fn security_group_name(mut self, value: String) -> Self {
        self.security_group_name = Some(value);
        self
    }
    pub fn security_group_uuid(mut self, value: String) -> Self {
        self.security_group_uuid = Some(value);
        self
    }
    pub fn source_type(mut self, value: SourceType) -> Self {
        self.source_type = Some(value);
        self
    }
    pub fn supply_chain_security_group_name(mut self, value: Patch<String>) -> Self {
        self.supply_chain_security_group_name = value;
        self
    }
    pub fn supply_chain_security_group_uuid(mut self, value: Patch<String>) -> Self {
        self.supply_chain_security_group_uuid = value;
        self
    }
    pub fn time_started(mut self, value: Patch<String>) -> Self {
        self.time_started = value;
        self
    }
    pub fn total_files_scanned(mut self, value: Patch<FiniteNumber>) -> Self {
        self.total_files_scanned = value;
        self
    }
    pub fn total_files_skipped(mut self, value: Patch<FiniteNumber>) -> Self {
        self.total_files_skipped = value;
        self
    }
    pub fn tsg_id(mut self, value: String) -> Self {
        self.tsg_id = Some(value);
        self
    }
    pub fn updated_at(mut self, value: String) -> Self {
        self.updated_at = Some(value);
        self
    }
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ScanBaseResponse> {
        Ok(ScanBaseResponse {
            channel: self
                .channel
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_by: self.created_by,
            enabled_rule_count_snapshot: self.enabled_rule_count_snapshot,
            error_code: self.error_code,
            error_message: self.error_message,
            eval_outcome: self
                .eval_outcome
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            eval_summary: self.eval_summary,
            labels: self.labels,
            model_formats: self.model_formats,
            model_uri: self
                .model_uri
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            model_uuid: self.model_uuid,
            model_version_uuid: self.model_version_uuid,
            owner: self
                .owner
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            scan_origin: self
                .scan_origin
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            scanner_version: self.scanner_version,
            sdk_version: self.sdk_version,
            security_group_name: self
                .security_group_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            security_group_uuid: self
                .security_group_uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            source_type: self
                .source_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            supply_chain_security_group_name: self.supply_chain_security_group_name,
            supply_chain_security_group_uuid: self.supply_chain_security_group_uuid,
            time_started: self.time_started,
            total_files_scanned: self.total_files_scanned,
            total_files_skipped: self.total_files_skipped,
            tsg_id: self
                .tsg_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ScanBaseResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ScanBaseResponse::parse(value, mode)
    }
}
impl fmt::Debug for ScanBaseResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanBaseResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ScanBaseResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanBaseResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_7ee8a666ef321e9c33fc498b`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ScanCreateRequest {
    #[serde(rename = "allow_patterns", default)]
    pub allow_patterns: Patch<Vec<String>>,
    #[serde(rename = "ignore_patterns", default)]
    pub ignore_patterns: Patch<Vec<String>>,
    #[serde(rename = "labels", default)]
    pub labels: Patch<Vec<Label>>,
    #[serde(rename = "model_author", default)]
    pub model_author: Patch<String>,
    #[serde(rename = "model_name", default)]
    pub model_name: Patch<String>,
    #[serde(rename = "model_uri")]
    pub model_uri: String,
    #[serde(rename = "model_version", default)]
    pub model_version: Patch<String>,
    #[serde(rename = "scan_details", default)]
    pub scan_details: Patch<ScanDetails>,
    #[serde(rename = "scan_origin", default)]
    pub scan_origin: Patch<ScanOrigin>,
    #[serde(rename = "security_group_uuid")]
    pub security_group_uuid: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ScanCreateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "allow_patterns",
            "ignore_patterns",
            "labels",
            "model_author",
            "model_name",
            "model_uri",
            "model_version",
            "scan_details",
            "scan_origin",
            "security_group_uuid",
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
        if !self.allow_patterns.is_unset() {
            map.serialize_entry("allow_patterns", &self.allow_patterns)?;
        }
        if !self.ignore_patterns.is_unset() {
            map.serialize_entry("ignore_patterns", &self.ignore_patterns)?;
        }
        if !self.labels.is_unset() {
            map.serialize_entry("labels", &self.labels)?;
        }
        if !self.model_author.is_unset() {
            map.serialize_entry("model_author", &self.model_author)?;
        }
        if !self.model_name.is_unset() {
            map.serialize_entry("model_name", &self.model_name)?;
        }
        map.serialize_entry("model_uri", &self.model_uri)?;
        if !self.model_version.is_unset() {
            map.serialize_entry("model_version", &self.model_version)?;
        }
        if !self.scan_details.is_unset() {
            map.serialize_entry("scan_details", &self.scan_details)?;
        }
        if !self.scan_origin.is_unset() {
            map.serialize_entry("scan_origin", &self.scan_origin)?;
        }
        map.serialize_entry("security_group_uuid", &self.security_group_uuid)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ScanCreateRequest {
    pub fn builder() -> ScanCreateRequestBuilder {
        ScanCreateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msd_7ee8a666ef321e9c33fc498b";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ScanCreateRequestBuilder {
    allow_patterns: Patch<Vec<String>>,
    ignore_patterns: Patch<Vec<String>>,
    labels: Patch<Vec<Label>>,
    model_author: Patch<String>,
    model_name: Patch<String>,
    model_uri: Option<String>,
    model_version: Patch<String>,
    scan_details: Patch<ScanDetails>,
    scan_origin: Patch<ScanOrigin>,
    security_group_uuid: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl ScanCreateRequestBuilder {
    pub fn allow_patterns(mut self, value: Patch<Vec<String>>) -> Self {
        self.allow_patterns = value;
        self
    }
    pub fn ignore_patterns(mut self, value: Patch<Vec<String>>) -> Self {
        self.ignore_patterns = value;
        self
    }
    pub fn labels(mut self, value: Patch<Vec<Label>>) -> Self {
        self.labels = value;
        self
    }
    pub fn model_author(mut self, value: Patch<String>) -> Self {
        self.model_author = value;
        self
    }
    pub fn model_name(mut self, value: Patch<String>) -> Self {
        self.model_name = value;
        self
    }
    pub fn model_uri(mut self, value: String) -> Self {
        self.model_uri = Some(value);
        self
    }
    pub fn model_version(mut self, value: Patch<String>) -> Self {
        self.model_version = value;
        self
    }
    pub fn scan_details(mut self, value: Patch<ScanDetails>) -> Self {
        self.scan_details = value;
        self
    }
    pub fn scan_origin(mut self, value: Patch<ScanOrigin>) -> Self {
        self.scan_origin = value;
        self
    }
    pub fn security_group_uuid(mut self, value: String) -> Self {
        self.security_group_uuid = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ScanCreateRequest> {
        Ok(ScanCreateRequest {
            allow_patterns: self.allow_patterns,
            ignore_patterns: self.ignore_patterns,
            labels: self.labels,
            model_author: self.model_author,
            model_name: self.model_name,
            model_uri: self
                .model_uri
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            model_version: self.model_version,
            scan_details: self.scan_details,
            scan_origin: self.scan_origin,
            security_group_uuid: self
                .security_group_uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ScanCreateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ScanCreateRequest::parse(value, mode)
    }
}
impl fmt::Debug for ScanCreateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanCreateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for ScanCreateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanCreateRequest([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_8f5b6e4417739ea367f60ee3`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ScanDetails {
    #[serde(rename = "error_code", default)]
    pub error_code: Patch<ErrorCodes>,
    #[serde(rename = "error_message", default)]
    pub error_message: Patch<String>,
    #[serde(rename = "files")]
    pub files: Vec<FileScanData>,
    #[serde(rename = "model_formats")]
    pub model_formats: Vec<String>,
    #[serde(rename = "model_size_bytes")]
    pub model_size_bytes: FiniteNumber,
    #[serde(rename = "scan_duration_ms")]
    pub scan_duration_ms: FiniteNumber,
    #[serde(rename = "scanner_version")]
    pub scanner_version: String,
    #[serde(rename = "time_started")]
    pub time_started: String,
    #[serde(rename = "total_files_scanned")]
    pub total_files_scanned: FiniteNumber,
    #[serde(rename = "total_files_skipped")]
    pub total_files_skipped: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ScanDetails {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "error_code",
            "error_message",
            "files",
            "model_formats",
            "model_size_bytes",
            "scan_duration_ms",
            "scanner_version",
            "time_started",
            "total_files_scanned",
            "total_files_skipped",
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
        if !self.error_code.is_unset() {
            map.serialize_entry("error_code", &self.error_code)?;
        }
        if !self.error_message.is_unset() {
            map.serialize_entry("error_message", &self.error_message)?;
        }
        map.serialize_entry("files", &self.files)?;
        map.serialize_entry("model_formats", &self.model_formats)?;
        map.serialize_entry("model_size_bytes", &self.model_size_bytes)?;
        map.serialize_entry("scan_duration_ms", &self.scan_duration_ms)?;
        map.serialize_entry("scanner_version", &self.scanner_version)?;
        map.serialize_entry("time_started", &self.time_started)?;
        map.serialize_entry("total_files_scanned", &self.total_files_scanned)?;
        map.serialize_entry("total_files_skipped", &self.total_files_skipped)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ScanDetails {
    pub fn builder() -> ScanDetailsBuilder {
        ScanDetailsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msd_8f5b6e4417739ea367f60ee3";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ScanDetailsBuilder {
    error_code: Patch<ErrorCodes>,
    error_message: Patch<String>,
    files: Option<Vec<FileScanData>>,
    model_formats: Option<Vec<String>>,
    model_size_bytes: Option<FiniteNumber>,
    scan_duration_ms: Option<FiniteNumber>,
    scanner_version: Option<String>,
    time_started: Option<String>,
    total_files_scanned: Option<FiniteNumber>,
    total_files_skipped: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl ScanDetailsBuilder {
    pub fn error_code(mut self, value: Patch<ErrorCodes>) -> Self {
        self.error_code = value;
        self
    }
    pub fn error_message(mut self, value: Patch<String>) -> Self {
        self.error_message = value;
        self
    }
    pub fn files(mut self, value: Vec<FileScanData>) -> Self {
        self.files = Some(value);
        self
    }
    pub fn model_formats(mut self, value: Vec<String>) -> Self {
        self.model_formats = Some(value);
        self
    }
    pub fn model_size_bytes(mut self, value: FiniteNumber) -> Self {
        self.model_size_bytes = Some(value);
        self
    }
    pub fn scan_duration_ms(mut self, value: FiniteNumber) -> Self {
        self.scan_duration_ms = Some(value);
        self
    }
    pub fn scanner_version(mut self, value: String) -> Self {
        self.scanner_version = Some(value);
        self
    }
    pub fn time_started(mut self, value: String) -> Self {
        self.time_started = Some(value);
        self
    }
    pub fn total_files_scanned(mut self, value: FiniteNumber) -> Self {
        self.total_files_scanned = Some(value);
        self
    }
    pub fn total_files_skipped(mut self, value: FiniteNumber) -> Self {
        self.total_files_skipped = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ScanDetails> {
        Ok(ScanDetails {
            error_code: self.error_code,
            error_message: self.error_message,
            files: self
                .files
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            model_formats: self
                .model_formats
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            model_size_bytes: self
                .model_size_bytes
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            scan_duration_ms: self
                .scan_duration_ms
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            scanner_version: self
                .scanner_version
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            time_started: self
                .time_started
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total_files_scanned: self
                .total_files_scanned
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total_files_skipped: self
                .total_files_skipped
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ScanDetails> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ScanDetails::parse(value, mode)
    }
}
impl fmt::Debug for ScanDetailsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanDetailsBuilder([REDACTED])")
    }
}
impl fmt::Debug for ScanDetails {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanDetails([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_8b71b7a2dde1acc387fd45d7`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ScanList {
    #[serde(rename = "count_capped", default)]
    pub count_capped: Optional<bool>,
    #[serde(rename = "pagination")]
    pub pagination: Pagination,
    #[serde(rename = "scans")]
    pub scans: Vec<ScanBaseResponse>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ScanList {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["count_capped", "pagination", "scans"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.count_capped.is_unset() {
            map.serialize_entry("count_capped", &self.count_capped)?;
        }
        map.serialize_entry("pagination", &self.pagination)?;
        map.serialize_entry("scans", &self.scans)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ScanList {
    pub fn builder() -> ScanListBuilder {
        ScanListBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msd_8b71b7a2dde1acc387fd45d7";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ScanListBuilder {
    count_capped: Optional<bool>,
    pagination: Option<Pagination>,
    scans: Option<Vec<ScanBaseResponse>>,
    extensions: Extensions<JsonValue>,
}
impl ScanListBuilder {
    pub fn count_capped(mut self, value: Optional<bool>) -> Self {
        self.count_capped = value;
        self
    }
    pub fn pagination(mut self, value: Pagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn scans(mut self, value: Vec<ScanBaseResponse>) -> Self {
        self.scans = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ScanList> {
        Ok(ScanList {
            count_capped: self.count_capped,
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            scans: self
                .scans
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ScanList> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ScanList::parse(value, mode)
    }
}
impl fmt::Debug for ScanListBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanListBuilder([REDACTED])")
    }
}
impl fmt::Debug for ScanList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanList([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_2eecf9b6f99af3b7f262796e`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ScanOrigin {
    MODELSECURITYSDK,
    MODELSECURITYAPI,
    MODELSECURITYFRONTEND,
    HUGGINGFACE,
    Unknown(String),
}
impl ScanOrigin {
    pub fn as_str(&self) -> &str {
        match self {
            Self::MODELSECURITYSDK => "MODEL_SECURITY_SDK",
            Self::MODELSECURITYAPI => "MODEL_SECURITY_API",
            Self::MODELSECURITYFRONTEND => "MODEL_SECURITY_FRONTEND",
            Self::HUGGINGFACE => "HUGGING_FACE",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for ScanOrigin {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ScanOrigin {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "MODEL_SECURITY_SDK" => Self::MODELSECURITYSDK,
            "MODEL_SECURITY_API" => Self::MODELSECURITYAPI,
            "MODEL_SECURITY_FRONTEND" => Self::MODELSECURITYFRONTEND,
            "HUGGING_FACE" => Self::HUGGINGFACE,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ScanOrigin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanOrigin([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_811a366388a660b22baa4dda`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SortByDateField {
    CreatedAt,
    UpdatedAt,
    Unknown(String),
}
impl SortByDateField {
    pub fn as_str(&self) -> &str {
        match self {
            Self::CreatedAt => "created_at",
            Self::UpdatedAt => "updated_at",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for SortByDateField {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for SortByDateField {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "created_at" => Self::CreatedAt,
            "updated_at" => Self::UpdatedAt,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for SortByDateField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SortByDateField([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_7c6dc57064f13349304abd62`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SortByFileField {
    Path,
    Type,
    Unknown(String),
}
impl SortByFileField {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Path => "path",
            Self::Type => "type",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for SortByFileField {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for SortByFileField {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "path" => Self::Path,
            "type" => Self::Type,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for SortByFileField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SortByFileField([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_fbe152dba527bc36e4942731`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SortByNameOrDateField {
    CreatedAt,
    UpdatedAt,
    Name,
    Unknown(String),
}
impl SortByNameOrDateField {
    pub fn as_str(&self) -> &str {
        match self {
            Self::CreatedAt => "created_at",
            Self::UpdatedAt => "updated_at",
            Self::Name => "name",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for SortByNameOrDateField {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for SortByNameOrDateField {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "created_at" => Self::CreatedAt,
            "updated_at" => Self::UpdatedAt,
            "name" => Self::Name,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for SortByNameOrDateField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SortByNameOrDateField([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_30a5a1af01c415899059be3e`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SortDirection {
    Asc,
    Desc,
    Unknown(String),
}
impl SortDirection {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Asc => "asc",
            Self::Desc => "desc",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for SortDirection {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for SortDirection {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "asc" => Self::Asc,
            "desc" => Self::Desc,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for SortDirection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SortDirection([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_2c8ba89d490c58f43d33bdbf`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SourceType {
    LOCAL,
    HUGGINGFACE,
    S3,
    GCS,
    AZURE,
    ARTIFACTORY,
    GITLAB,
    ALL,
    Unknown(String),
}
impl SourceType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::LOCAL => "LOCAL",
            Self::HUGGINGFACE => "HUGGING_FACE",
            Self::S3 => "S3",
            Self::GCS => "GCS",
            Self::AZURE => "AZURE",
            Self::ARTIFACTORY => "ARTIFACTORY",
            Self::GITLAB => "GITLAB",
            Self::ALL => "ALL",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for SourceType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for SourceType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "LOCAL" => Self::LOCAL,
            "HUGGING_FACE" => Self::HUGGINGFACE,
            "S3" => Self::S3,
            "GCS" => Self::GCS,
            "AZURE" => Self::AZURE,
            "ARTIFACTORY" => Self::ARTIFACTORY,
            "GITLAB" => Self::GITLAB,
            "ALL" => Self::ALL,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for SourceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SourceType([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_b5766b91ce28836eca47aa1b`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SupplyChainArtifactScanStatus {
    CLASSIFYING,
    ANALYZING,
    PARTIALLYCOMPLETED,
    COMPLETED,
    FAILED,
    Unknown(String),
}
impl SupplyChainArtifactScanStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::CLASSIFYING => "CLASSIFYING",
            Self::ANALYZING => "ANALYZING",
            Self::PARTIALLYCOMPLETED => "PARTIALLY_COMPLETED",
            Self::COMPLETED => "COMPLETED",
            Self::FAILED => "FAILED",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for SupplyChainArtifactScanStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for SupplyChainArtifactScanStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "CLASSIFYING" => Self::CLASSIFYING,
            "ANALYZING" => Self::ANALYZING,
            "PARTIALLY_COMPLETED" => Self::PARTIALLYCOMPLETED,
            "COMPLETED" => Self::COMPLETED,
            "FAILED" => Self::FAILED,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for SupplyChainArtifactScanStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SupplyChainArtifactScanStatus([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_4de78eb20dc1d478ba427760`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SupplyChainArtifactType {
    SKILL,
    Unknown(String),
}
impl SupplyChainArtifactType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::SKILL => "SKILL",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for SupplyChainArtifactType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for SupplyChainArtifactType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "SKILL" => Self::SKILL,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for SupplyChainArtifactType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SupplyChainArtifactType([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_ea2943a3f0671d971ebc4690`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ThreatCategory {
    PAITARV100,
    PAITGGUF100,
    PAITGGUF101,
    PAITKERAS100,
    PAITKERAS101,
    PAITKERAS102,
    PAITJOBLIB100,
    PAITJOBLIB101,
    PAITPKL100,
    PAITPKL101,
    PAITPYTCH100,
    PAITPYTCH101,
    PAITEXDIR100,
    PAITEXDIR101,
    PAITONNX200,
    PAITTF200,
    PAITLMAFL300,
    PAITLITERT300,
    PAITLITERT301,
    PAITLITERT302,
    PAITKERAS300,
    PAITKERAS301,
    PAITTCHST300,
    PAITTCHST301,
    PAITTF300,
    PAITTF301,
    PAITTF302,
    PAITTMT300,
    PAITTMT301,
    UNAPPROVEDFORMATS,
    Unknown(String),
}
impl ThreatCategory {
    pub fn as_str(&self) -> &str {
        match self {
            Self::PAITARV100 => "PAIT-ARV-100",
            Self::PAITGGUF100 => "PAIT-GGUF-100",
            Self::PAITGGUF101 => "PAIT-GGUF-101",
            Self::PAITKERAS100 => "PAIT-KERAS-100",
            Self::PAITKERAS101 => "PAIT-KERAS-101",
            Self::PAITKERAS102 => "PAIT-KERAS-102",
            Self::PAITJOBLIB100 => "PAIT-JOBLIB-100",
            Self::PAITJOBLIB101 => "PAIT-JOBLIB-101",
            Self::PAITPKL100 => "PAIT-PKL-100",
            Self::PAITPKL101 => "PAIT-PKL-101",
            Self::PAITPYTCH100 => "PAIT-PYTCH-100",
            Self::PAITPYTCH101 => "PAIT-PYTCH-101",
            Self::PAITEXDIR100 => "PAIT-EXDIR-100",
            Self::PAITEXDIR101 => "PAIT-EXDIR-101",
            Self::PAITONNX200 => "PAIT-ONNX-200",
            Self::PAITTF200 => "PAIT-TF-200",
            Self::PAITLMAFL300 => "PAIT-LMAFL-300",
            Self::PAITLITERT300 => "PAIT-LITERT-300",
            Self::PAITLITERT301 => "PAIT-LITERT-301",
            Self::PAITLITERT302 => "PAIT-LITERT-302",
            Self::PAITKERAS300 => "PAIT-KERAS-300",
            Self::PAITKERAS301 => "PAIT-KERAS-301",
            Self::PAITTCHST300 => "PAIT-TCHST-300",
            Self::PAITTCHST301 => "PAIT-TCHST-301",
            Self::PAITTF300 => "PAIT-TF-300",
            Self::PAITTF301 => "PAIT-TF-301",
            Self::PAITTF302 => "PAIT-TF-302",
            Self::PAITTMT300 => "PAIT-TMT-300",
            Self::PAITTMT301 => "PAIT-TMT-301",
            Self::UNAPPROVEDFORMATS => "UNAPPROVED_FORMATS",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for ThreatCategory {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ThreatCategory {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "PAIT-ARV-100" => Self::PAITARV100,
            "PAIT-GGUF-100" => Self::PAITGGUF100,
            "PAIT-GGUF-101" => Self::PAITGGUF101,
            "PAIT-KERAS-100" => Self::PAITKERAS100,
            "PAIT-KERAS-101" => Self::PAITKERAS101,
            "PAIT-KERAS-102" => Self::PAITKERAS102,
            "PAIT-JOBLIB-100" => Self::PAITJOBLIB100,
            "PAIT-JOBLIB-101" => Self::PAITJOBLIB101,
            "PAIT-PKL-100" => Self::PAITPKL100,
            "PAIT-PKL-101" => Self::PAITPKL101,
            "PAIT-PYTCH-100" => Self::PAITPYTCH100,
            "PAIT-PYTCH-101" => Self::PAITPYTCH101,
            "PAIT-EXDIR-100" => Self::PAITEXDIR100,
            "PAIT-EXDIR-101" => Self::PAITEXDIR101,
            "PAIT-ONNX-200" => Self::PAITONNX200,
            "PAIT-TF-200" => Self::PAITTF200,
            "PAIT-LMAFL-300" => Self::PAITLMAFL300,
            "PAIT-LITERT-300" => Self::PAITLITERT300,
            "PAIT-LITERT-301" => Self::PAITLITERT301,
            "PAIT-LITERT-302" => Self::PAITLITERT302,
            "PAIT-KERAS-300" => Self::PAITKERAS300,
            "PAIT-KERAS-301" => Self::PAITKERAS301,
            "PAIT-TCHST-300" => Self::PAITTCHST300,
            "PAIT-TCHST-301" => Self::PAITTCHST301,
            "PAIT-TF-300" => Self::PAITTF300,
            "PAIT-TF-301" => Self::PAITTF301,
            "PAIT-TF-302" => Self::PAITTF302,
            "PAIT-TMT-300" => Self::PAITTMT300,
            "PAIT-TMT-301" => Self::PAITTMT301,
            "UNAPPROVED_FORMATS" => Self::UNAPPROVEDFORMATS,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ThreatCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ThreatCategory([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_57d6429dac791be4760baa58`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct UploadSubmission {
    #[serde(rename = "checksum_crc32c")]
    pub checksum_crc32c: String,
    #[serde(rename = "scan_uuid")]
    pub scan_uuid: String,
    #[serde(rename = "uri", default)]
    pub uri: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for UploadSubmission {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["checksum_crc32c", "scan_uuid", "uri"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("checksum_crc32c", &self.checksum_crc32c)?;
        map.serialize_entry("scan_uuid", &self.scan_uuid)?;
        if !self.uri.is_unset() {
            map.serialize_entry("uri", &self.uri)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl UploadSubmission {
    pub fn builder() -> UploadSubmissionBuilder {
        UploadSubmissionBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msd_57d6429dac791be4760baa58";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct UploadSubmissionBuilder {
    checksum_crc32c: Option<String>,
    scan_uuid: Option<String>,
    uri: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl UploadSubmissionBuilder {
    pub fn checksum_crc32c(mut self, value: String) -> Self {
        self.checksum_crc32c = Some(value);
        self
    }
    pub fn scan_uuid(mut self, value: String) -> Self {
        self.scan_uuid = Some(value);
        self
    }
    pub fn uri(mut self, value: Patch<String>) -> Self {
        self.uri = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<UploadSubmission> {
        Ok(UploadSubmission {
            checksum_crc32c: self
                .checksum_crc32c
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            scan_uuid: self
                .scan_uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            uri: self.uri,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<UploadSubmission> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        UploadSubmission::parse(value, mode)
    }
}
impl fmt::Debug for UploadSubmissionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UploadSubmissionBuilder([REDACTED])")
    }
}
impl fmt::Debug for UploadSubmission {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UploadSubmission([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_329bdfca5421aed70d6593b7`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ValidationError {
    #[serde(rename = "ctx", default)]
    pub ctx: Optional<TypedMap<JsonValue>>,
    #[serde(rename = "input", default)]
    pub input: Patch<JsonValue>,
    #[serde(rename = "loc")]
    pub loc: Vec<ValidationErrorLocItem>,
    #[serde(rename = "msg")]
    pub msg: String,
    #[serde(rename = "type")]
    pub r#type: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ValidationError {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["ctx", "input", "loc", "msg", "type"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.ctx.is_unset() {
            map.serialize_entry("ctx", &self.ctx)?;
        }
        if !self.input.is_unset() {
            map.serialize_entry("input", &self.input)?;
        }
        map.serialize_entry("loc", &self.loc)?;
        map.serialize_entry("msg", &self.msg)?;
        map.serialize_entry("type", &self.r#type)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ValidationError {
    pub fn builder() -> ValidationErrorBuilder {
        ValidationErrorBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msd_329bdfca5421aed70d6593b7";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ValidationErrorBuilder {
    ctx: Optional<TypedMap<JsonValue>>,
    input: Patch<JsonValue>,
    loc: Option<Vec<ValidationErrorLocItem>>,
    msg: Option<String>,
    r#type: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl ValidationErrorBuilder {
    pub fn ctx(mut self, value: Optional<TypedMap<JsonValue>>) -> Self {
        self.ctx = value;
        self
    }
    pub fn input(mut self, value: Patch<JsonValue>) -> Self {
        self.input = value;
        self
    }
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
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ValidationError> {
        Ok(ValidationError {
            ctx: self.ctx,
            input: self.input,
            loc: self
                .loc
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            msg: self
                .msg
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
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

/// Native typed contract for vendor schema `s_pan5c22_msd_b5ca96537d2c6e4dd8bdbb13`. Validate wire constraints with `validation::parse`.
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

/// Native typed contract for vendor schema `s_pan5c22_msd_97e5d58d5e325d9a81aa84a6`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize)]
#[serde(transparent)]
pub struct ValidationErrorLocItemVariant2(FiniteNumber);
impl ValidationErrorLocItemVariant2 {
    pub fn new(value: FiniteNumber) -> crate::Result<Self> {
        crate::validation::parse(
            "s_pan5c22_msd_97e5d58d5e325d9a81aa84a6",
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

/// Native typed contract for vendor schema `s_pan5c22_msd_4d3bb997445e96bf4ab71421`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ViolationList {
    #[serde(rename = "pagination")]
    pub pagination: Pagination,
    #[serde(rename = "violations")]
    pub violations: Vec<ViolationResponse>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ViolationList {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["pagination", "violations"];
        if self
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
        map.serialize_entry("violations", &self.violations)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ViolationList {
    pub fn builder() -> ViolationListBuilder {
        ViolationListBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msd_4d3bb997445e96bf4ab71421";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ViolationListBuilder {
    pagination: Option<Pagination>,
    violations: Option<Vec<ViolationResponse>>,
    extensions: Extensions<JsonValue>,
}
impl ViolationListBuilder {
    pub fn pagination(mut self, value: Pagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn violations(mut self, value: Vec<ViolationResponse>) -> Self {
        self.violations = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ViolationList> {
        Ok(ViolationList {
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            violations: self
                .violations
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ViolationList> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ViolationList::parse(value, mode)
    }
}
impl fmt::Debug for ViolationListBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ViolationListBuilder([REDACTED])")
    }
}
impl fmt::Debug for ViolationList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ViolationList([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_c926db00a6fa3d73b4e82aca`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ViolationRemediation {
    #[serde(rename = "steps")]
    pub steps: Vec<String>,
    #[serde(rename = "url", default)]
    pub url: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ViolationRemediation {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["steps", "url"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("steps", &self.steps)?;
        if !self.url.is_unset() {
            map.serialize_entry("url", &self.url)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ViolationRemediation {
    pub fn builder() -> ViolationRemediationBuilder {
        ViolationRemediationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msd_c926db00a6fa3d73b4e82aca";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ViolationRemediationBuilder {
    steps: Option<Vec<String>>,
    url: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl ViolationRemediationBuilder {
    pub fn steps(mut self, value: Vec<String>) -> Self {
        self.steps = Some(value);
        self
    }
    pub fn url(mut self, value: Patch<String>) -> Self {
        self.url = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ViolationRemediation> {
        Ok(ViolationRemediation {
            steps: self
                .steps
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            url: self.url,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ViolationRemediation> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ViolationRemediation::parse(value, mode)
    }
}
impl fmt::Debug for ViolationRemediationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ViolationRemediationBuilder([REDACTED])")
    }
}
impl fmt::Debug for ViolationRemediation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ViolationRemediation([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msd_9e78d6b6f2fc87856ccf562f`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ViolationResponse {
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "description")]
    pub description: String,
    #[serde(rename = "file", default)]
    pub file: Patch<String>,
    #[serde(rename = "hash", default)]
    pub hash: Patch<String>,
    #[serde(rename = "insights_url", default)]
    pub insights_url: Patch<String>,
    #[serde(rename = "module", default)]
    pub module: Patch<String>,
    #[serde(rename = "operator", default)]
    pub operator: Patch<String>,
    #[serde(rename = "remediation", default)]
    pub remediation: Patch<ViolationRemediation>,
    #[serde(rename = "rule_description")]
    pub rule_description: String,
    #[serde(rename = "rule_instance_state")]
    pub rule_instance_state: RuleState,
    #[serde(rename = "rule_instance_uuid")]
    pub rule_instance_uuid: String,
    #[serde(rename = "rule_name")]
    pub rule_name: String,
    #[serde(rename = "rule_origin", default)]
    pub rule_origin: Optional<RuleOrigin>,
    #[serde(rename = "threat", default)]
    pub threat: Patch<ThreatCategory>,
    #[serde(rename = "threat_description", default)]
    pub threat_description: Patch<String>,
    #[serde(rename = "threat_kb_url", default)]
    pub threat_kb_url: Patch<String>,
    #[serde(rename = "tsg_id")]
    pub tsg_id: String,
    #[serde(rename = "updated_at")]
    pub updated_at: String,
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ViolationResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "created_at",
            "description",
            "file",
            "hash",
            "insights_url",
            "module",
            "operator",
            "remediation",
            "rule_description",
            "rule_instance_state",
            "rule_instance_uuid",
            "rule_name",
            "rule_origin",
            "threat",
            "threat_description",
            "threat_kb_url",
            "tsg_id",
            "updated_at",
            "uuid",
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
        map.serialize_entry("description", &self.description)?;
        if !self.file.is_unset() {
            map.serialize_entry("file", &self.file)?;
        }
        if !self.hash.is_unset() {
            map.serialize_entry("hash", &self.hash)?;
        }
        if !self.insights_url.is_unset() {
            map.serialize_entry("insights_url", &self.insights_url)?;
        }
        if !self.module.is_unset() {
            map.serialize_entry("module", &self.module)?;
        }
        if !self.operator.is_unset() {
            map.serialize_entry("operator", &self.operator)?;
        }
        if !self.remediation.is_unset() {
            map.serialize_entry("remediation", &self.remediation)?;
        }
        map.serialize_entry("rule_description", &self.rule_description)?;
        map.serialize_entry("rule_instance_state", &self.rule_instance_state)?;
        map.serialize_entry("rule_instance_uuid", &self.rule_instance_uuid)?;
        map.serialize_entry("rule_name", &self.rule_name)?;
        if !self.rule_origin.is_unset() {
            map.serialize_entry("rule_origin", &self.rule_origin)?;
        }
        if !self.threat.is_unset() {
            map.serialize_entry("threat", &self.threat)?;
        }
        if !self.threat_description.is_unset() {
            map.serialize_entry("threat_description", &self.threat_description)?;
        }
        if !self.threat_kb_url.is_unset() {
            map.serialize_entry("threat_kb_url", &self.threat_kb_url)?;
        }
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("updated_at", &self.updated_at)?;
        map.serialize_entry("uuid", &self.uuid)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ViolationResponse {
    pub fn builder() -> ViolationResponseBuilder {
        ViolationResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msd_9e78d6b6f2fc87856ccf562f";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ViolationResponseBuilder {
    created_at: Option<String>,
    description: Option<String>,
    file: Patch<String>,
    hash: Patch<String>,
    insights_url: Patch<String>,
    module: Patch<String>,
    operator: Patch<String>,
    remediation: Patch<ViolationRemediation>,
    rule_description: Option<String>,
    rule_instance_state: Option<RuleState>,
    rule_instance_uuid: Option<String>,
    rule_name: Option<String>,
    rule_origin: Optional<RuleOrigin>,
    threat: Patch<ThreatCategory>,
    threat_description: Patch<String>,
    threat_kb_url: Patch<String>,
    tsg_id: Option<String>,
    updated_at: Option<String>,
    uuid: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl ViolationResponseBuilder {
    pub fn created_at(mut self, value: String) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    pub fn file(mut self, value: Patch<String>) -> Self {
        self.file = value;
        self
    }
    pub fn hash(mut self, value: Patch<String>) -> Self {
        self.hash = value;
        self
    }
    pub fn insights_url(mut self, value: Patch<String>) -> Self {
        self.insights_url = value;
        self
    }
    pub fn module(mut self, value: Patch<String>) -> Self {
        self.module = value;
        self
    }
    pub fn operator(mut self, value: Patch<String>) -> Self {
        self.operator = value;
        self
    }
    pub fn remediation(mut self, value: Patch<ViolationRemediation>) -> Self {
        self.remediation = value;
        self
    }
    pub fn rule_description(mut self, value: String) -> Self {
        self.rule_description = Some(value);
        self
    }
    pub fn rule_instance_state(mut self, value: RuleState) -> Self {
        self.rule_instance_state = Some(value);
        self
    }
    pub fn rule_instance_uuid(mut self, value: String) -> Self {
        self.rule_instance_uuid = Some(value);
        self
    }
    pub fn rule_name(mut self, value: String) -> Self {
        self.rule_name = Some(value);
        self
    }
    pub fn rule_origin(mut self, value: Optional<RuleOrigin>) -> Self {
        self.rule_origin = value;
        self
    }
    pub fn threat(mut self, value: Patch<ThreatCategory>) -> Self {
        self.threat = value;
        self
    }
    pub fn threat_description(mut self, value: Patch<String>) -> Self {
        self.threat_description = value;
        self
    }
    pub fn threat_kb_url(mut self, value: Patch<String>) -> Self {
        self.threat_kb_url = value;
        self
    }
    pub fn tsg_id(mut self, value: String) -> Self {
        self.tsg_id = Some(value);
        self
    }
    pub fn updated_at(mut self, value: String) -> Self {
        self.updated_at = Some(value);
        self
    }
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ViolationResponse> {
        Ok(ViolationResponse {
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            file: self.file,
            hash: self.hash,
            insights_url: self.insights_url,
            module: self.module,
            operator: self.operator,
            remediation: self.remediation,
            rule_description: self
                .rule_description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rule_instance_state: self
                .rule_instance_state
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rule_instance_uuid: self
                .rule_instance_uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rule_name: self
                .rule_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rule_origin: self.rule_origin,
            threat: self.threat,
            threat_description: self.threat_description,
            threat_kb_url: self.threat_kb_url,
            tsg_id: self
                .tsg_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ViolationResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ViolationResponse::parse(value, mode)
    }
}
impl fmt::Debug for ViolationResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ViolationResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ViolationResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ViolationResponse([REDACTED])")
    }
}
