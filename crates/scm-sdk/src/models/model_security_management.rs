//! Generated from the pinned Model Security management plane specification (pan.dev 5c22b41).
//! Regenerate with tools/generate_models.py; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::support::*;
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract for vendor schema `s_pan5c22_msm_7145008a8a17d288d49f5eac`. Validate wire constraints with `validation::parse`.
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

/// Native typed contract for vendor schema `s_pan5c22_msm_c4dcaf5348685c7877950bb0`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ArtifactOverrideCreateRequest {
    #[serde(rename = "artifact_name")]
    pub artifact_name: String,
    #[serde(rename = "artifact_type")]
    pub artifact_type: ArtifactOverrideCreateRequestArtifactType,
    #[serde(rename = "decision")]
    pub decision: OverrideDecision,
    #[serde(rename = "fingerprint")]
    pub fingerprint: String,
    #[serde(rename = "original_scan_uuid", default)]
    pub original_scan_uuid: Patch<String>,
    #[serde(rename = "reason", default)]
    pub reason: Patch<String>,
    #[serde(rename = "trusted_by")]
    pub trusted_by: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ArtifactOverrideCreateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "artifact_name",
            "artifact_type",
            "decision",
            "fingerprint",
            "original_scan_uuid",
            "reason",
            "trusted_by",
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
        map.serialize_entry("artifact_name", &self.artifact_name)?;
        map.serialize_entry("artifact_type", &self.artifact_type)?;
        map.serialize_entry("decision", &self.decision)?;
        map.serialize_entry("fingerprint", &self.fingerprint)?;
        if !self.original_scan_uuid.is_unset() {
            map.serialize_entry("original_scan_uuid", &self.original_scan_uuid)?;
        }
        if !self.reason.is_unset() {
            map.serialize_entry("reason", &self.reason)?;
        }
        map.serialize_entry("trusted_by", &self.trusted_by)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ArtifactOverrideCreateRequest {
    pub fn builder() -> ArtifactOverrideCreateRequestBuilder {
        ArtifactOverrideCreateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_c4dcaf5348685c7877950bb0";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ArtifactOverrideCreateRequestBuilder {
    artifact_name: Option<String>,
    artifact_type: Option<ArtifactOverrideCreateRequestArtifactType>,
    decision: Option<OverrideDecision>,
    fingerprint: Option<String>,
    original_scan_uuid: Patch<String>,
    reason: Patch<String>,
    trusted_by: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl ArtifactOverrideCreateRequestBuilder {
    pub fn artifact_name(mut self, value: String) -> Self {
        self.artifact_name = Some(value);
        self
    }
    pub fn artifact_type(mut self, value: ArtifactOverrideCreateRequestArtifactType) -> Self {
        self.artifact_type = Some(value);
        self
    }
    pub fn decision(mut self, value: OverrideDecision) -> Self {
        self.decision = Some(value);
        self
    }
    pub fn fingerprint(mut self, value: String) -> Self {
        self.fingerprint = Some(value);
        self
    }
    pub fn original_scan_uuid(mut self, value: Patch<String>) -> Self {
        self.original_scan_uuid = value;
        self
    }
    pub fn reason(mut self, value: Patch<String>) -> Self {
        self.reason = value;
        self
    }
    pub fn trusted_by(mut self, value: String) -> Self {
        self.trusted_by = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ArtifactOverrideCreateRequest> {
        Ok(ArtifactOverrideCreateRequest {
            artifact_name: self
                .artifact_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            artifact_type: self
                .artifact_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            decision: self
                .decision
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            fingerprint: self
                .fingerprint
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            original_scan_uuid: self.original_scan_uuid,
            reason: self.reason,
            trusted_by: self
                .trusted_by
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ArtifactOverrideCreateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ArtifactOverrideCreateRequest::parse(value, mode)
    }
}
impl fmt::Debug for ArtifactOverrideCreateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ArtifactOverrideCreateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for ArtifactOverrideCreateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ArtifactOverrideCreateRequest([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_a39caa49508a8b873d6a9f24`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ArtifactOverrideCreateRequestArtifactType {
    SKILL,
    Unknown(String),
}
impl ArtifactOverrideCreateRequestArtifactType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::SKILL => "SKILL",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for ArtifactOverrideCreateRequestArtifactType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ArtifactOverrideCreateRequestArtifactType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "SKILL" => Self::SKILL,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ArtifactOverrideCreateRequestArtifactType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ArtifactOverrideCreateRequestArtifactType([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_75c0f151f76e97db19bb9005`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ArtifactOverrideResponse {
    #[serde(rename = "artifact_name")]
    pub artifact_name: String,
    #[serde(rename = "artifact_type")]
    pub artifact_type: ArtifactOverrideResponseArtifactType,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "created_by")]
    pub created_by: String,
    #[serde(rename = "decision")]
    pub decision: OverrideDecision,
    #[serde(rename = "fingerprint")]
    pub fingerprint: String,
    #[serde(rename = "original_scan_uuid")]
    pub original_scan_uuid: Nullable<String>,
    #[serde(rename = "reason")]
    pub reason: Nullable<String>,
    #[serde(rename = "trusted_by")]
    pub trusted_by: String,
    #[serde(rename = "tsg_id")]
    pub tsg_id: String,
    #[serde(rename = "updated_at")]
    pub updated_at: String,
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(rename = "version")]
    pub version: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ArtifactOverrideResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "artifact_name",
            "artifact_type",
            "created_at",
            "created_by",
            "decision",
            "fingerprint",
            "original_scan_uuid",
            "reason",
            "trusted_by",
            "tsg_id",
            "updated_at",
            "uuid",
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
        map.serialize_entry("artifact_name", &self.artifact_name)?;
        map.serialize_entry("artifact_type", &self.artifact_type)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("created_by", &self.created_by)?;
        map.serialize_entry("decision", &self.decision)?;
        map.serialize_entry("fingerprint", &self.fingerprint)?;
        map.serialize_entry("original_scan_uuid", &self.original_scan_uuid)?;
        map.serialize_entry("reason", &self.reason)?;
        map.serialize_entry("trusted_by", &self.trusted_by)?;
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("updated_at", &self.updated_at)?;
        map.serialize_entry("uuid", &self.uuid)?;
        map.serialize_entry("version", &self.version)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ArtifactOverrideResponse {
    pub fn builder() -> ArtifactOverrideResponseBuilder {
        ArtifactOverrideResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_75c0f151f76e97db19bb9005";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ArtifactOverrideResponseBuilder {
    artifact_name: Option<String>,
    artifact_type: Option<ArtifactOverrideResponseArtifactType>,
    created_at: Option<String>,
    created_by: Option<String>,
    decision: Option<OverrideDecision>,
    fingerprint: Option<String>,
    original_scan_uuid: Option<Nullable<String>>,
    reason: Option<Nullable<String>>,
    trusted_by: Option<String>,
    tsg_id: Option<String>,
    updated_at: Option<String>,
    uuid: Option<String>,
    version: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl ArtifactOverrideResponseBuilder {
    pub fn artifact_name(mut self, value: String) -> Self {
        self.artifact_name = Some(value);
        self
    }
    pub fn artifact_type(mut self, value: ArtifactOverrideResponseArtifactType) -> Self {
        self.artifact_type = Some(value);
        self
    }
    pub fn created_at(mut self, value: String) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn created_by(mut self, value: String) -> Self {
        self.created_by = Some(value);
        self
    }
    pub fn decision(mut self, value: OverrideDecision) -> Self {
        self.decision = Some(value);
        self
    }
    pub fn fingerprint(mut self, value: String) -> Self {
        self.fingerprint = Some(value);
        self
    }
    pub fn original_scan_uuid(mut self, value: Nullable<String>) -> Self {
        self.original_scan_uuid = Some(value);
        self
    }
    pub fn reason(mut self, value: Nullable<String>) -> Self {
        self.reason = Some(value);
        self
    }
    pub fn trusted_by(mut self, value: String) -> Self {
        self.trusted_by = Some(value);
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
    pub fn version(mut self, value: FiniteNumber) -> Self {
        self.version = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ArtifactOverrideResponse> {
        Ok(ArtifactOverrideResponse {
            artifact_name: self
                .artifact_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            artifact_type: self
                .artifact_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_by: self
                .created_by
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            decision: self
                .decision
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            fingerprint: self
                .fingerprint
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            original_scan_uuid: self
                .original_scan_uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            reason: self
                .reason
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            trusted_by: self
                .trusted_by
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
            version: self
                .version
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ArtifactOverrideResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ArtifactOverrideResponse::parse(value, mode)
    }
}
impl fmt::Debug for ArtifactOverrideResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ArtifactOverrideResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ArtifactOverrideResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ArtifactOverrideResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_c8d453c4cd659c2ac6f5c698`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ArtifactOverrideResponseArtifactType {
    SKILL,
    Unknown(String),
}
impl ArtifactOverrideResponseArtifactType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::SKILL => "SKILL",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for ArtifactOverrideResponseArtifactType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ArtifactOverrideResponseArtifactType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "SKILL" => Self::SKILL,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ArtifactOverrideResponseArtifactType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ArtifactOverrideResponseArtifactType([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_3b9d8efc4ea4ee7d6ef2a787`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ArtifactSGSummary {
    #[serde(rename = "artifact_sg_uuid")]
    pub artifact_sg_uuid: String,
    #[serde(rename = "artifact_type")]
    pub artifact_type: SupplyChainArtifactType,
    #[serde(rename = "enabled_rule_count")]
    pub enabled_rule_count: FiniteNumber,
    #[serde(rename = "source_type", default)]
    pub source_type: Patch<SourceType>,
    #[serde(rename = "state")]
    pub state: ModelSecurityGroupState,
    #[serde(rename = "version")]
    pub version: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ArtifactSGSummary {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "artifact_sg_uuid",
            "artifact_type",
            "enabled_rule_count",
            "source_type",
            "state",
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
        map.serialize_entry("artifact_sg_uuid", &self.artifact_sg_uuid)?;
        map.serialize_entry("artifact_type", &self.artifact_type)?;
        map.serialize_entry("enabled_rule_count", &self.enabled_rule_count)?;
        if !self.source_type.is_unset() {
            map.serialize_entry("source_type", &self.source_type)?;
        }
        map.serialize_entry("state", &self.state)?;
        map.serialize_entry("version", &self.version)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ArtifactSGSummary {
    pub fn builder() -> ArtifactSGSummaryBuilder {
        ArtifactSGSummaryBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_3b9d8efc4ea4ee7d6ef2a787";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ArtifactSGSummaryBuilder {
    artifact_sg_uuid: Option<String>,
    artifact_type: Option<SupplyChainArtifactType>,
    enabled_rule_count: Option<FiniteNumber>,
    source_type: Patch<SourceType>,
    state: Option<ModelSecurityGroupState>,
    version: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl ArtifactSGSummaryBuilder {
    pub fn artifact_sg_uuid(mut self, value: String) -> Self {
        self.artifact_sg_uuid = Some(value);
        self
    }
    pub fn artifact_type(mut self, value: SupplyChainArtifactType) -> Self {
        self.artifact_type = Some(value);
        self
    }
    pub fn enabled_rule_count(mut self, value: FiniteNumber) -> Self {
        self.enabled_rule_count = Some(value);
        self
    }
    pub fn source_type(mut self, value: Patch<SourceType>) -> Self {
        self.source_type = value;
        self
    }
    pub fn state(mut self, value: ModelSecurityGroupState) -> Self {
        self.state = Some(value);
        self
    }
    pub fn version(mut self, value: FiniteNumber) -> Self {
        self.version = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ArtifactSGSummary> {
        Ok(ArtifactSGSummary {
            artifact_sg_uuid: self
                .artifact_sg_uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            artifact_type: self
                .artifact_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            enabled_rule_count: self
                .enabled_rule_count
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            source_type: self.source_type,
            state: self
                .state
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            version: self
                .version
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ArtifactSGSummary> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ArtifactSGSummary::parse(value, mode)
    }
}
impl fmt::Debug for ArtifactSGSummaryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ArtifactSGSummaryBuilder([REDACTED])")
    }
}
impl fmt::Debug for ArtifactSGSummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ArtifactSGSummary([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_b1ca5819bd32a90d850a6705`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ArtifactSecurityGroupCreateRequest {
    #[serde(rename = "rule_configurations", default)]
    pub rule_configurations: Optional<TypedMap<RuleConfiguration>>,
    #[serde(rename = "source_type")]
    pub source_type: SourceType,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ArtifactSecurityGroupCreateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["rule_configurations", "source_type"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.rule_configurations.is_unset() {
            map.serialize_entry("rule_configurations", &self.rule_configurations)?;
        }
        map.serialize_entry("source_type", &self.source_type)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ArtifactSecurityGroupCreateRequest {
    pub fn builder() -> ArtifactSecurityGroupCreateRequestBuilder {
        ArtifactSecurityGroupCreateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_b1ca5819bd32a90d850a6705";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ArtifactSecurityGroupCreateRequestBuilder {
    rule_configurations: Optional<TypedMap<RuleConfiguration>>,
    source_type: Option<SourceType>,
    extensions: Extensions<JsonValue>,
}
impl ArtifactSecurityGroupCreateRequestBuilder {
    pub fn rule_configurations(mut self, value: Optional<TypedMap<RuleConfiguration>>) -> Self {
        self.rule_configurations = value;
        self
    }
    pub fn source_type(mut self, value: SourceType) -> Self {
        self.source_type = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ArtifactSecurityGroupCreateRequest> {
        Ok(ArtifactSecurityGroupCreateRequest {
            rule_configurations: self.rule_configurations,
            source_type: self
                .source_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ArtifactSecurityGroupCreateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ArtifactSecurityGroupCreateRequest::parse(value, mode)
    }
}
impl fmt::Debug for ArtifactSecurityGroupCreateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ArtifactSecurityGroupCreateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for ArtifactSecurityGroupCreateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ArtifactSecurityGroupCreateRequest([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_89e55ebe01d77f7bb05d42ad`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BatchAssignCustomRuleRequest {
    #[serde(rename = "assignments")]
    pub assignments: Vec<CustomRuleAssignment>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BatchAssignCustomRuleRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["assignments"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("assignments", &self.assignments)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BatchAssignCustomRuleRequest {
    pub fn builder() -> BatchAssignCustomRuleRequestBuilder {
        BatchAssignCustomRuleRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_89e55ebe01d77f7bb05d42ad";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct BatchAssignCustomRuleRequestBuilder {
    assignments: Option<Vec<CustomRuleAssignment>>,
    extensions: Extensions<JsonValue>,
}
impl BatchAssignCustomRuleRequestBuilder {
    pub fn assignments(mut self, value: Vec<CustomRuleAssignment>) -> Self {
        self.assignments = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BatchAssignCustomRuleRequest> {
        Ok(BatchAssignCustomRuleRequest {
            assignments: self
                .assignments
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<BatchAssignCustomRuleRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        BatchAssignCustomRuleRequest::parse(value, mode)
    }
}
impl fmt::Debug for BatchAssignCustomRuleRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BatchAssignCustomRuleRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for BatchAssignCustomRuleRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BatchAssignCustomRuleRequest([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_2277fb32983c8d088c88c9d4`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BatchAssignCustomRuleResponse {
    #[serde(rename = "results")]
    pub results: Vec<CustomRuleAssignmentResult>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BatchAssignCustomRuleResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["results"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("results", &self.results)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BatchAssignCustomRuleResponse {
    pub fn builder() -> BatchAssignCustomRuleResponseBuilder {
        BatchAssignCustomRuleResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_2277fb32983c8d088c88c9d4";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct BatchAssignCustomRuleResponseBuilder {
    results: Option<Vec<CustomRuleAssignmentResult>>,
    extensions: Extensions<JsonValue>,
}
impl BatchAssignCustomRuleResponseBuilder {
    pub fn results(mut self, value: Vec<CustomRuleAssignmentResult>) -> Self {
        self.results = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BatchAssignCustomRuleResponse> {
        Ok(BatchAssignCustomRuleResponse {
            results: self
                .results
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<BatchAssignCustomRuleResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        BatchAssignCustomRuleResponse::parse(value, mode)
    }
}
impl fmt::Debug for BatchAssignCustomRuleResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BatchAssignCustomRuleResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for BatchAssignCustomRuleResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BatchAssignCustomRuleResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_f627705c55a9719b1831a739`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ConditionGroupInput {
    #[serde(rename = "conditions")]
    pub conditions: Vec<ConditionGroupInputConditionsItem>,
    #[serde(rename = "operator")]
    pub operator: ConditionGroupInputOperator,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ConditionGroupInput {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["conditions", "operator"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("conditions", &self.conditions)?;
        map.serialize_entry("operator", &self.operator)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ConditionGroupInput {
    pub fn builder() -> ConditionGroupInputBuilder {
        ConditionGroupInputBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_f627705c55a9719b1831a739";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ConditionGroupInputBuilder {
    conditions: Option<Vec<ConditionGroupInputConditionsItem>>,
    operator: Option<ConditionGroupInputOperator>,
    extensions: Extensions<JsonValue>,
}
impl ConditionGroupInputBuilder {
    pub fn conditions(mut self, value: Vec<ConditionGroupInputConditionsItem>) -> Self {
        self.conditions = Some(value);
        self
    }
    pub fn operator(mut self, value: ConditionGroupInputOperator) -> Self {
        self.operator = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ConditionGroupInput> {
        Ok(ConditionGroupInput {
            conditions: self
                .conditions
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
    ) -> crate::Result<ConditionGroupInput> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ConditionGroupInput::parse(value, mode)
    }
}
impl fmt::Debug for ConditionGroupInputBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ConditionGroupInputBuilder([REDACTED])")
    }
}
impl fmt::Debug for ConditionGroupInput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ConditionGroupInput([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_bc46ddf6e329f3bf9124170f`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum ConditionGroupInputConditionsItem {
    Variant1(LabelCondition),
    Variant2(RuleResultCondition),
    Variant3(ConditionGroupInput),
    Unknown(JsonValue),
}
impl fmt::Debug for ConditionGroupInputConditionsItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ConditionGroupInputConditionsItem([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_2a91a10fe0b659168160542a`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ConditionGroupInputOperator {
    And,
    Or,
    Unknown(String),
}
impl ConditionGroupInputOperator {
    pub fn as_str(&self) -> &str {
        match self {
            Self::And => "and",
            Self::Or => "or",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for ConditionGroupInputOperator {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ConditionGroupInputOperator {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "and" => Self::And,
            "or" => Self::Or,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ConditionGroupInputOperator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ConditionGroupInputOperator([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_93c930eb83a1cc756d9a9a63`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ConditionGroupOutput {
    #[serde(rename = "conditions")]
    pub conditions: Vec<ConditionGroupOutputConditionsItem>,
    #[serde(rename = "operator")]
    pub operator: ConditionGroupOutputOperator,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ConditionGroupOutput {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["conditions", "operator"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("conditions", &self.conditions)?;
        map.serialize_entry("operator", &self.operator)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ConditionGroupOutput {
    pub fn builder() -> ConditionGroupOutputBuilder {
        ConditionGroupOutputBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_93c930eb83a1cc756d9a9a63";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ConditionGroupOutputBuilder {
    conditions: Option<Vec<ConditionGroupOutputConditionsItem>>,
    operator: Option<ConditionGroupOutputOperator>,
    extensions: Extensions<JsonValue>,
}
impl ConditionGroupOutputBuilder {
    pub fn conditions(mut self, value: Vec<ConditionGroupOutputConditionsItem>) -> Self {
        self.conditions = Some(value);
        self
    }
    pub fn operator(mut self, value: ConditionGroupOutputOperator) -> Self {
        self.operator = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ConditionGroupOutput> {
        Ok(ConditionGroupOutput {
            conditions: self
                .conditions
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
    ) -> crate::Result<ConditionGroupOutput> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ConditionGroupOutput::parse(value, mode)
    }
}
impl fmt::Debug for ConditionGroupOutputBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ConditionGroupOutputBuilder([REDACTED])")
    }
}
impl fmt::Debug for ConditionGroupOutput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ConditionGroupOutput([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_bba67a261388a0975c11ca87`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum ConditionGroupOutputConditionsItem {
    Variant1(LabelCondition),
    Variant2(RuleResultCondition),
    Variant3(ConditionGroupOutput),
    Unknown(JsonValue),
}
impl fmt::Debug for ConditionGroupOutputConditionsItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ConditionGroupOutputConditionsItem([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_d58e6e04e0d2b9fe04b26592`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ConditionGroupOutputOperator {
    And,
    Or,
    Unknown(String),
}
impl ConditionGroupOutputOperator {
    pub fn as_str(&self) -> &str {
        match self {
            Self::And => "and",
            Self::Or => "or",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for ConditionGroupOutputOperator {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ConditionGroupOutputOperator {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "and" => Self::And,
            "or" => Self::Or,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ConditionGroupOutputOperator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ConditionGroupOutputOperator([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_e8250208834bd2ba99e1eb87`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CursorPagination {
    #[serde(rename = "next_token", default)]
    pub next_token: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CursorPagination {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["next_token"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.next_token.is_unset() {
            map.serialize_entry("next_token", &self.next_token)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CursorPagination {
    pub fn builder() -> CursorPaginationBuilder {
        CursorPaginationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_e8250208834bd2ba99e1eb87";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CursorPaginationBuilder {
    next_token: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl CursorPaginationBuilder {
    pub fn next_token(mut self, value: Patch<String>) -> Self {
        self.next_token = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CursorPagination> {
        Ok(CursorPagination {
            next_token: self.next_token,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<CursorPagination> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CursorPagination::parse(value, mode)
    }
}
impl fmt::Debug for CursorPaginationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CursorPaginationBuilder([REDACTED])")
    }
}
impl fmt::Debug for CursorPagination {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CursorPagination([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_0d797fed86cfa0b8e6bb7784`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CustomRuleAssignment {
    #[serde(rename = "security_group_uuid")]
    pub security_group_uuid: String,
    #[serde(rename = "state")]
    pub state: RuleState,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CustomRuleAssignment {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["security_group_uuid", "state"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("security_group_uuid", &self.security_group_uuid)?;
        map.serialize_entry("state", &self.state)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomRuleAssignment {
    pub fn builder() -> CustomRuleAssignmentBuilder {
        CustomRuleAssignmentBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_0d797fed86cfa0b8e6bb7784";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CustomRuleAssignmentBuilder {
    security_group_uuid: Option<String>,
    state: Option<RuleState>,
    extensions: Extensions<JsonValue>,
}
impl CustomRuleAssignmentBuilder {
    pub fn security_group_uuid(mut self, value: String) -> Self {
        self.security_group_uuid = Some(value);
        self
    }
    pub fn state(mut self, value: RuleState) -> Self {
        self.state = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomRuleAssignment> {
        Ok(CustomRuleAssignment {
            security_group_uuid: self
                .security_group_uuid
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
    ) -> crate::Result<CustomRuleAssignment> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CustomRuleAssignment::parse(value, mode)
    }
}
impl fmt::Debug for CustomRuleAssignmentBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomRuleAssignmentBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomRuleAssignment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomRuleAssignment([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_2508386bce8834e99fb41f09`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CustomRuleAssignmentResult {
    #[serde(rename = "error", default)]
    pub error: Patch<String>,
    #[serde(rename = "rule_instance_uuid", default)]
    pub rule_instance_uuid: Patch<String>,
    #[serde(rename = "security_group_uuid")]
    pub security_group_uuid: String,
    #[serde(rename = "status")]
    pub status: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CustomRuleAssignmentResult {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "error",
            "rule_instance_uuid",
            "security_group_uuid",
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
        if !self.error.is_unset() {
            map.serialize_entry("error", &self.error)?;
        }
        if !self.rule_instance_uuid.is_unset() {
            map.serialize_entry("rule_instance_uuid", &self.rule_instance_uuid)?;
        }
        map.serialize_entry("security_group_uuid", &self.security_group_uuid)?;
        map.serialize_entry("status", &self.status)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomRuleAssignmentResult {
    pub fn builder() -> CustomRuleAssignmentResultBuilder {
        CustomRuleAssignmentResultBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_2508386bce8834e99fb41f09";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CustomRuleAssignmentResultBuilder {
    error: Patch<String>,
    rule_instance_uuid: Patch<String>,
    security_group_uuid: Option<String>,
    status: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl CustomRuleAssignmentResultBuilder {
    pub fn error(mut self, value: Patch<String>) -> Self {
        self.error = value;
        self
    }
    pub fn rule_instance_uuid(mut self, value: Patch<String>) -> Self {
        self.rule_instance_uuid = value;
        self
    }
    pub fn security_group_uuid(mut self, value: String) -> Self {
        self.security_group_uuid = Some(value);
        self
    }
    pub fn status(mut self, value: String) -> Self {
        self.status = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomRuleAssignmentResult> {
        Ok(CustomRuleAssignmentResult {
            error: self.error,
            rule_instance_uuid: self.rule_instance_uuid,
            security_group_uuid: self
                .security_group_uuid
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
    ) -> crate::Result<CustomRuleAssignmentResult> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CustomRuleAssignmentResult::parse(value, mode)
    }
}
impl fmt::Debug for CustomRuleAssignmentResultBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomRuleAssignmentResultBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomRuleAssignmentResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomRuleAssignmentResult([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_f90efdb10049d8479bee5975`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CustomRuleCreateRequest {
    #[serde(rename = "artifact_type", default)]
    pub artifact_type: Optional<SupplyChainArtifactType>,
    #[serde(rename = "compatible_sources")]
    pub compatible_sources: Vec<SourceType>,
    #[serde(rename = "condition")]
    pub condition: CustomRuleCreateRequestCondition,
    #[serde(rename = "description", default)]
    pub description: Optional<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "remediation_message", default)]
    pub remediation_message: Patch<String>,
    #[serde(rename = "rule_action", default)]
    pub rule_action: Optional<CustomRuleCreateRequestRuleAction>,
    #[serde(rename = "violation_message")]
    pub violation_message: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CustomRuleCreateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "artifact_type",
            "compatible_sources",
            "condition",
            "description",
            "name",
            "remediation_message",
            "rule_action",
            "violation_message",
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
        map.serialize_entry("compatible_sources", &self.compatible_sources)?;
        map.serialize_entry("condition", &self.condition)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.remediation_message.is_unset() {
            map.serialize_entry("remediation_message", &self.remediation_message)?;
        }
        if !self.rule_action.is_unset() {
            map.serialize_entry("rule_action", &self.rule_action)?;
        }
        map.serialize_entry("violation_message", &self.violation_message)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomRuleCreateRequest {
    pub fn builder() -> CustomRuleCreateRequestBuilder {
        CustomRuleCreateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_f90efdb10049d8479bee5975";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CustomRuleCreateRequestBuilder {
    artifact_type: Optional<SupplyChainArtifactType>,
    compatible_sources: Option<Vec<SourceType>>,
    condition: Option<CustomRuleCreateRequestCondition>,
    description: Optional<String>,
    name: Option<String>,
    remediation_message: Patch<String>,
    rule_action: Optional<CustomRuleCreateRequestRuleAction>,
    violation_message: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl CustomRuleCreateRequestBuilder {
    pub fn artifact_type(mut self, value: Optional<SupplyChainArtifactType>) -> Self {
        self.artifact_type = value;
        self
    }
    pub fn compatible_sources(mut self, value: Vec<SourceType>) -> Self {
        self.compatible_sources = Some(value);
        self
    }
    pub fn condition(mut self, value: CustomRuleCreateRequestCondition) -> Self {
        self.condition = Some(value);
        self
    }
    pub fn description(mut self, value: Optional<String>) -> Self {
        self.description = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn remediation_message(mut self, value: Patch<String>) -> Self {
        self.remediation_message = value;
        self
    }
    pub fn rule_action(mut self, value: Optional<CustomRuleCreateRequestRuleAction>) -> Self {
        self.rule_action = value;
        self
    }
    pub fn violation_message(mut self, value: String) -> Self {
        self.violation_message = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomRuleCreateRequest> {
        Ok(CustomRuleCreateRequest {
            artifact_type: self.artifact_type,
            compatible_sources: self
                .compatible_sources
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            condition: self
                .condition
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            remediation_message: self.remediation_message,
            rule_action: self.rule_action,
            violation_message: self
                .violation_message
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CustomRuleCreateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CustomRuleCreateRequest::parse(value, mode)
    }
}
impl fmt::Debug for CustomRuleCreateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomRuleCreateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomRuleCreateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomRuleCreateRequest([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_e632f9f80176122abd106c28`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum CustomRuleCreateRequestCondition {
    Variant1(LabelCondition),
    Variant2(RuleResultCondition),
    Variant3(ConditionGroupInput),
    Unknown(JsonValue),
}
impl fmt::Debug for CustomRuleCreateRequestCondition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomRuleCreateRequestCondition([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_f2acd0925b87cd599305e655`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CustomRuleCreateRequestRuleAction {
    FAIL,
    PASS,
    Unknown(String),
}
impl CustomRuleCreateRequestRuleAction {
    pub fn as_str(&self) -> &str {
        match self {
            Self::FAIL => "FAIL",
            Self::PASS => "PASS",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for CustomRuleCreateRequestRuleAction {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for CustomRuleCreateRequestRuleAction {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "FAIL" => Self::FAIL,
            "PASS" => Self::PASS,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for CustomRuleCreateRequestRuleAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomRuleCreateRequestRuleAction([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_76dfc4793baa2894866bac0e`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CustomRuleInstanceSummary {
    #[serde(rename = "description")]
    pub description: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CustomRuleInstanceSummary {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["description", "name", "uuid"];
        if self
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
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("uuid", &self.uuid)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomRuleInstanceSummary {
    pub fn builder() -> CustomRuleInstanceSummaryBuilder {
        CustomRuleInstanceSummaryBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_76dfc4793baa2894866bac0e";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CustomRuleInstanceSummaryBuilder {
    description: Option<String>,
    name: Option<String>,
    uuid: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl CustomRuleInstanceSummaryBuilder {
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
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
    pub fn build(self) -> crate::Result<CustomRuleInstanceSummary> {
        Ok(CustomRuleInstanceSummary {
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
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
    ) -> crate::Result<CustomRuleInstanceSummary> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CustomRuleInstanceSummary::parse(value, mode)
    }
}
impl fmt::Debug for CustomRuleInstanceSummaryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomRuleInstanceSummaryBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomRuleInstanceSummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomRuleInstanceSummary([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_f4468669b68275d68430730e`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CustomRuleListItem {
    #[serde(rename = "artifact_type")]
    pub artifact_type: SupplyChainArtifactType,
    #[serde(rename = "compatible_sources")]
    pub compatible_sources: Vec<SourceType>,
    #[serde(rename = "condition", default)]
    pub condition: Patch<CustomRuleListItemCondition>,
    #[serde(rename = "created_at", default)]
    pub created_at: Patch<String>,
    #[serde(rename = "created_by")]
    pub created_by: Nullable<String>,
    #[serde(rename = "description")]
    pub description: String,
    #[serde(rename = "enabled_security_group_count", default)]
    pub enabled_security_group_count: Patch<FiniteNumber>,
    #[serde(rename = "is_archived")]
    pub is_archived: bool,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "remediation_message")]
    pub remediation_message: Nullable<String>,
    #[serde(rename = "rule_action", default)]
    pub rule_action: Patch<CustomRuleListItemRuleAction>,
    #[serde(rename = "tsg_id")]
    pub tsg_id: String,
    #[serde(rename = "updated_at", default)]
    pub updated_at: Patch<String>,
    #[serde(rename = "updated_by")]
    pub updated_by: Nullable<String>,
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(rename = "violation_message")]
    pub violation_message: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CustomRuleListItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "artifact_type",
            "compatible_sources",
            "condition",
            "created_at",
            "created_by",
            "description",
            "enabled_security_group_count",
            "is_archived",
            "name",
            "remediation_message",
            "rule_action",
            "tsg_id",
            "updated_at",
            "updated_by",
            "uuid",
            "violation_message",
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
        map.serialize_entry("artifact_type", &self.artifact_type)?;
        map.serialize_entry("compatible_sources", &self.compatible_sources)?;
        if !self.condition.is_unset() {
            map.serialize_entry("condition", &self.condition)?;
        }
        if !self.created_at.is_unset() {
            map.serialize_entry("created_at", &self.created_at)?;
        }
        map.serialize_entry("created_by", &self.created_by)?;
        map.serialize_entry("description", &self.description)?;
        if !self.enabled_security_group_count.is_unset() {
            map.serialize_entry(
                "enabled_security_group_count",
                &self.enabled_security_group_count,
            )?;
        }
        map.serialize_entry("is_archived", &self.is_archived)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("remediation_message", &self.remediation_message)?;
        if !self.rule_action.is_unset() {
            map.serialize_entry("rule_action", &self.rule_action)?;
        }
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        if !self.updated_at.is_unset() {
            map.serialize_entry("updated_at", &self.updated_at)?;
        }
        map.serialize_entry("updated_by", &self.updated_by)?;
        map.serialize_entry("uuid", &self.uuid)?;
        map.serialize_entry("violation_message", &self.violation_message)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomRuleListItem {
    pub fn builder() -> CustomRuleListItemBuilder {
        CustomRuleListItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_f4468669b68275d68430730e";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CustomRuleListItemBuilder {
    artifact_type: Option<SupplyChainArtifactType>,
    compatible_sources: Option<Vec<SourceType>>,
    condition: Patch<CustomRuleListItemCondition>,
    created_at: Patch<String>,
    created_by: Option<Nullable<String>>,
    description: Option<String>,
    enabled_security_group_count: Patch<FiniteNumber>,
    is_archived: Option<bool>,
    name: Option<String>,
    remediation_message: Option<Nullable<String>>,
    rule_action: Patch<CustomRuleListItemRuleAction>,
    tsg_id: Option<String>,
    updated_at: Patch<String>,
    updated_by: Option<Nullable<String>>,
    uuid: Option<String>,
    violation_message: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl CustomRuleListItemBuilder {
    pub fn artifact_type(mut self, value: SupplyChainArtifactType) -> Self {
        self.artifact_type = Some(value);
        self
    }
    pub fn compatible_sources(mut self, value: Vec<SourceType>) -> Self {
        self.compatible_sources = Some(value);
        self
    }
    pub fn condition(mut self, value: Patch<CustomRuleListItemCondition>) -> Self {
        self.condition = value;
        self
    }
    pub fn created_at(mut self, value: Patch<String>) -> Self {
        self.created_at = value;
        self
    }
    pub fn created_by(mut self, value: Nullable<String>) -> Self {
        self.created_by = Some(value);
        self
    }
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    pub fn enabled_security_group_count(mut self, value: Patch<FiniteNumber>) -> Self {
        self.enabled_security_group_count = value;
        self
    }
    pub fn is_archived(mut self, value: bool) -> Self {
        self.is_archived = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn remediation_message(mut self, value: Nullable<String>) -> Self {
        self.remediation_message = Some(value);
        self
    }
    pub fn rule_action(mut self, value: Patch<CustomRuleListItemRuleAction>) -> Self {
        self.rule_action = value;
        self
    }
    pub fn tsg_id(mut self, value: String) -> Self {
        self.tsg_id = Some(value);
        self
    }
    pub fn updated_at(mut self, value: Patch<String>) -> Self {
        self.updated_at = value;
        self
    }
    pub fn updated_by(mut self, value: Nullable<String>) -> Self {
        self.updated_by = Some(value);
        self
    }
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
        self
    }
    pub fn violation_message(mut self, value: String) -> Self {
        self.violation_message = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomRuleListItem> {
        Ok(CustomRuleListItem {
            artifact_type: self
                .artifact_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            compatible_sources: self
                .compatible_sources
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            condition: self.condition,
            created_at: self.created_at,
            created_by: self
                .created_by
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            enabled_security_group_count: self.enabled_security_group_count,
            is_archived: self
                .is_archived
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            remediation_message: self
                .remediation_message
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rule_action: self.rule_action,
            tsg_id: self
                .tsg_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated_at: self.updated_at,
            updated_by: self
                .updated_by
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            violation_message: self
                .violation_message
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CustomRuleListItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CustomRuleListItem::parse(value, mode)
    }
}
impl fmt::Debug for CustomRuleListItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomRuleListItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomRuleListItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomRuleListItem([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_37c21985656bc5a4cd85698f`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum CustomRuleListItemCondition {
    Variant1(LabelCondition),
    Variant2(RuleResultCondition),
    Variant3(ConditionGroupOutput),
    Unknown(JsonValue),
}
impl fmt::Debug for CustomRuleListItemCondition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomRuleListItemCondition([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_7c5b45f741a1f65c16cf2f6c`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CustomRuleListItemRuleAction {
    FAIL,
    PASS,
    Unknown(String),
}
impl CustomRuleListItemRuleAction {
    pub fn as_str(&self) -> &str {
        match self {
            Self::FAIL => "FAIL",
            Self::PASS => "PASS",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for CustomRuleListItemRuleAction {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for CustomRuleListItemRuleAction {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "FAIL" => Self::FAIL,
            "PASS" => Self::PASS,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for CustomRuleListItemRuleAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomRuleListItemRuleAction([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_40462cdb32990a0cc282fc57`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CustomRuleResponse {
    #[serde(rename = "artifact_type")]
    pub artifact_type: SupplyChainArtifactType,
    #[serde(rename = "compatible_sources")]
    pub compatible_sources: Vec<SourceType>,
    #[serde(rename = "condition", default)]
    pub condition: Patch<CustomRuleResponseCondition>,
    #[serde(rename = "created_at", default)]
    pub created_at: Patch<String>,
    #[serde(rename = "created_by")]
    pub created_by: Nullable<String>,
    #[serde(rename = "description")]
    pub description: String,
    #[serde(rename = "is_archived")]
    pub is_archived: bool,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "remediation_message")]
    pub remediation_message: Nullable<String>,
    #[serde(rename = "rule_action", default)]
    pub rule_action: Patch<CustomRuleResponseRuleAction>,
    #[serde(rename = "tsg_id")]
    pub tsg_id: String,
    #[serde(rename = "updated_at", default)]
    pub updated_at: Patch<String>,
    #[serde(rename = "updated_by")]
    pub updated_by: Nullable<String>,
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(rename = "violation_message")]
    pub violation_message: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CustomRuleResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "artifact_type",
            "compatible_sources",
            "condition",
            "created_at",
            "created_by",
            "description",
            "is_archived",
            "name",
            "remediation_message",
            "rule_action",
            "tsg_id",
            "updated_at",
            "updated_by",
            "uuid",
            "violation_message",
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
        map.serialize_entry("artifact_type", &self.artifact_type)?;
        map.serialize_entry("compatible_sources", &self.compatible_sources)?;
        if !self.condition.is_unset() {
            map.serialize_entry("condition", &self.condition)?;
        }
        if !self.created_at.is_unset() {
            map.serialize_entry("created_at", &self.created_at)?;
        }
        map.serialize_entry("created_by", &self.created_by)?;
        map.serialize_entry("description", &self.description)?;
        map.serialize_entry("is_archived", &self.is_archived)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("remediation_message", &self.remediation_message)?;
        if !self.rule_action.is_unset() {
            map.serialize_entry("rule_action", &self.rule_action)?;
        }
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        if !self.updated_at.is_unset() {
            map.serialize_entry("updated_at", &self.updated_at)?;
        }
        map.serialize_entry("updated_by", &self.updated_by)?;
        map.serialize_entry("uuid", &self.uuid)?;
        map.serialize_entry("violation_message", &self.violation_message)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomRuleResponse {
    pub fn builder() -> CustomRuleResponseBuilder {
        CustomRuleResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_40462cdb32990a0cc282fc57";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CustomRuleResponseBuilder {
    artifact_type: Option<SupplyChainArtifactType>,
    compatible_sources: Option<Vec<SourceType>>,
    condition: Patch<CustomRuleResponseCondition>,
    created_at: Patch<String>,
    created_by: Option<Nullable<String>>,
    description: Option<String>,
    is_archived: Option<bool>,
    name: Option<String>,
    remediation_message: Option<Nullable<String>>,
    rule_action: Patch<CustomRuleResponseRuleAction>,
    tsg_id: Option<String>,
    updated_at: Patch<String>,
    updated_by: Option<Nullable<String>>,
    uuid: Option<String>,
    violation_message: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl CustomRuleResponseBuilder {
    pub fn artifact_type(mut self, value: SupplyChainArtifactType) -> Self {
        self.artifact_type = Some(value);
        self
    }
    pub fn compatible_sources(mut self, value: Vec<SourceType>) -> Self {
        self.compatible_sources = Some(value);
        self
    }
    pub fn condition(mut self, value: Patch<CustomRuleResponseCondition>) -> Self {
        self.condition = value;
        self
    }
    pub fn created_at(mut self, value: Patch<String>) -> Self {
        self.created_at = value;
        self
    }
    pub fn created_by(mut self, value: Nullable<String>) -> Self {
        self.created_by = Some(value);
        self
    }
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    pub fn is_archived(mut self, value: bool) -> Self {
        self.is_archived = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn remediation_message(mut self, value: Nullable<String>) -> Self {
        self.remediation_message = Some(value);
        self
    }
    pub fn rule_action(mut self, value: Patch<CustomRuleResponseRuleAction>) -> Self {
        self.rule_action = value;
        self
    }
    pub fn tsg_id(mut self, value: String) -> Self {
        self.tsg_id = Some(value);
        self
    }
    pub fn updated_at(mut self, value: Patch<String>) -> Self {
        self.updated_at = value;
        self
    }
    pub fn updated_by(mut self, value: Nullable<String>) -> Self {
        self.updated_by = Some(value);
        self
    }
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
        self
    }
    pub fn violation_message(mut self, value: String) -> Self {
        self.violation_message = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomRuleResponse> {
        Ok(CustomRuleResponse {
            artifact_type: self
                .artifact_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            compatible_sources: self
                .compatible_sources
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            condition: self.condition,
            created_at: self.created_at,
            created_by: self
                .created_by
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            is_archived: self
                .is_archived
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            remediation_message: self
                .remediation_message
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rule_action: self.rule_action,
            tsg_id: self
                .tsg_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated_at: self.updated_at,
            updated_by: self
                .updated_by
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            violation_message: self
                .violation_message
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CustomRuleResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CustomRuleResponse::parse(value, mode)
    }
}
impl fmt::Debug for CustomRuleResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomRuleResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomRuleResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomRuleResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_82dc9e03fea8fc5c39e12220`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum CustomRuleResponseCondition {
    Variant1(LabelCondition),
    Variant2(RuleResultCondition),
    Variant3(ConditionGroupOutput),
    Unknown(JsonValue),
}
impl fmt::Debug for CustomRuleResponseCondition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomRuleResponseCondition([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_4668612fa284b9c34dd5a4b8`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CustomRuleResponseRuleAction {
    FAIL,
    PASS,
    Unknown(String),
}
impl CustomRuleResponseRuleAction {
    pub fn as_str(&self) -> &str {
        match self {
            Self::FAIL => "FAIL",
            Self::PASS => "PASS",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for CustomRuleResponseRuleAction {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for CustomRuleResponseRuleAction {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "FAIL" => Self::FAIL,
            "PASS" => Self::PASS,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for CustomRuleResponseRuleAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomRuleResponseRuleAction([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_907189c4604a6d4528ef8071`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CustomRuleSecurityGroup {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "rule_state")]
    pub rule_state: RuleState,
    #[serde(rename = "source_type")]
    pub source_type: SourceType,
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CustomRuleSecurityGroup {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "rule_state", "source_type", "uuid"];
        if self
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
        map.serialize_entry("rule_state", &self.rule_state)?;
        map.serialize_entry("source_type", &self.source_type)?;
        map.serialize_entry("uuid", &self.uuid)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomRuleSecurityGroup {
    pub fn builder() -> CustomRuleSecurityGroupBuilder {
        CustomRuleSecurityGroupBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_907189c4604a6d4528ef8071";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CustomRuleSecurityGroupBuilder {
    name: Option<String>,
    rule_state: Option<RuleState>,
    source_type: Option<SourceType>,
    uuid: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl CustomRuleSecurityGroupBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn rule_state(mut self, value: RuleState) -> Self {
        self.rule_state = Some(value);
        self
    }
    pub fn source_type(mut self, value: SourceType) -> Self {
        self.source_type = Some(value);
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
    pub fn build(self) -> crate::Result<CustomRuleSecurityGroup> {
        Ok(CustomRuleSecurityGroup {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rule_state: self
                .rule_state
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            source_type: self
                .source_type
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
    ) -> crate::Result<CustomRuleSecurityGroup> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CustomRuleSecurityGroup::parse(value, mode)
    }
}
impl fmt::Debug for CustomRuleSecurityGroupBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomRuleSecurityGroupBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomRuleSecurityGroup {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomRuleSecurityGroup([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_4506b6fde0ec76ece0632a4c`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CustomRuleUpdateRequest {
    #[serde(rename = "condition", default)]
    pub condition: Patch<CustomRuleUpdateRequestCondition>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "remediation_message", default)]
    pub remediation_message: Patch<String>,
    #[serde(rename = "rule_action", default)]
    pub rule_action: Patch<CustomRuleUpdateRequestRuleAction>,
    #[serde(rename = "violation_message", default)]
    pub violation_message: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CustomRuleUpdateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "condition",
            "description",
            "name",
            "remediation_message",
            "rule_action",
            "violation_message",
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
        if !self.condition.is_unset() {
            map.serialize_entry("condition", &self.condition)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.remediation_message.is_unset() {
            map.serialize_entry("remediation_message", &self.remediation_message)?;
        }
        if !self.rule_action.is_unset() {
            map.serialize_entry("rule_action", &self.rule_action)?;
        }
        if !self.violation_message.is_unset() {
            map.serialize_entry("violation_message", &self.violation_message)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomRuleUpdateRequest {
    pub fn builder() -> CustomRuleUpdateRequestBuilder {
        CustomRuleUpdateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_4506b6fde0ec76ece0632a4c";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CustomRuleUpdateRequestBuilder {
    condition: Patch<CustomRuleUpdateRequestCondition>,
    description: Patch<String>,
    name: Patch<String>,
    remediation_message: Patch<String>,
    rule_action: Patch<CustomRuleUpdateRequestRuleAction>,
    violation_message: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl CustomRuleUpdateRequestBuilder {
    pub fn condition(mut self, value: Patch<CustomRuleUpdateRequestCondition>) -> Self {
        self.condition = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn remediation_message(mut self, value: Patch<String>) -> Self {
        self.remediation_message = value;
        self
    }
    pub fn rule_action(mut self, value: Patch<CustomRuleUpdateRequestRuleAction>) -> Self {
        self.rule_action = value;
        self
    }
    pub fn violation_message(mut self, value: Patch<String>) -> Self {
        self.violation_message = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomRuleUpdateRequest> {
        Ok(CustomRuleUpdateRequest {
            condition: self.condition,
            description: self.description,
            name: self.name,
            remediation_message: self.remediation_message,
            rule_action: self.rule_action,
            violation_message: self.violation_message,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CustomRuleUpdateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CustomRuleUpdateRequest::parse(value, mode)
    }
}
impl fmt::Debug for CustomRuleUpdateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomRuleUpdateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomRuleUpdateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomRuleUpdateRequest([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_6d6a9583292f3bd761e16a29`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum CustomRuleUpdateRequestCondition {
    Variant1(LabelCondition),
    Variant2(RuleResultCondition),
    Variant3(ConditionGroupInput),
    Unknown(JsonValue),
}
impl fmt::Debug for CustomRuleUpdateRequestCondition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomRuleUpdateRequestCondition([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_25275ab6e490a60c23f9f465`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CustomRuleUpdateRequestRuleAction {
    FAIL,
    PASS,
    Unknown(String),
}
impl CustomRuleUpdateRequestRuleAction {
    pub fn as_str(&self) -> &str {
        match self {
            Self::FAIL => "FAIL",
            Self::PASS => "PASS",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for CustomRuleUpdateRequestRuleAction {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for CustomRuleUpdateRequestRuleAction {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "FAIL" => Self::FAIL,
            "PASS" => Self::PASS,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for CustomRuleUpdateRequestRuleAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomRuleUpdateRequestRuleAction([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_53ac78138530b59e0d1e7acc`. Validate wire constraints with `validation::parse`.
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
    pub const SCHEMA: &'static str = "s_pan5c22_msm_53ac78138530b59e0d1e7acc";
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

/// Native typed contract for vendor schema `s_pan5c22_msm_08c1a1a7d954032e96ece667`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct LabelCondition {
    #[serde(rename = "key")]
    pub key: String,
    #[serde(rename = "operator")]
    pub operator: LabelConditionOperator,
    #[serde(rename = "type")]
    pub r#type: LabelConditionType,
    #[serde(rename = "value", default)]
    pub value: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for LabelCondition {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["key", "operator", "type", "value"];
        if self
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
        map.serialize_entry("operator", &self.operator)?;
        map.serialize_entry("type", &self.r#type)?;
        if !self.value.is_unset() {
            map.serialize_entry("value", &self.value)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl LabelCondition {
    pub fn builder() -> LabelConditionBuilder {
        LabelConditionBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_08c1a1a7d954032e96ece667";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct LabelConditionBuilder {
    key: Option<String>,
    operator: Option<LabelConditionOperator>,
    r#type: Option<LabelConditionType>,
    value: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl LabelConditionBuilder {
    pub fn key(mut self, value: String) -> Self {
        self.key = Some(value);
        self
    }
    pub fn operator(mut self, value: LabelConditionOperator) -> Self {
        self.operator = Some(value);
        self
    }
    pub fn r#type(mut self, value: LabelConditionType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn value(mut self, value: Patch<String>) -> Self {
        self.value = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<LabelCondition> {
        Ok(LabelCondition {
            key: self
                .key
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            operator: self
                .operator
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            value: self.value,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<LabelCondition> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        LabelCondition::parse(value, mode)
    }
}
impl fmt::Debug for LabelConditionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LabelConditionBuilder([REDACTED])")
    }
}
impl fmt::Debug for LabelCondition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LabelCondition([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_e19da159daa2556a57dee21c`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum LabelConditionOperator {
    Equals,
    NotEquals,
    Exists,
    NotExists,
    Unknown(String),
}
impl LabelConditionOperator {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Equals => "equals",
            Self::NotEquals => "not_equals",
            Self::Exists => "exists",
            Self::NotExists => "not_exists",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for LabelConditionOperator {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for LabelConditionOperator {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "equals" => Self::Equals,
            "not_equals" => Self::NotEquals,
            "exists" => Self::Exists,
            "not_exists" => Self::NotExists,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for LabelConditionOperator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LabelConditionOperator([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_d9f2c6faa9ff5a541e7dbdd3`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum LabelConditionType {
    Label,
}
impl LabelConditionType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Label => "label",
        }
    }
}
impl Serialize for LabelConditionType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for LabelConditionType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "label" => Ok(Self::Label),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for LabelConditionType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LabelConditionType([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_5908e8acd4df3730abf090e3`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ListArtifactOverridesResponse {
    #[serde(rename = "artifact_overrides")]
    pub artifact_overrides: Vec<ArtifactOverrideResponse>,
    #[serde(rename = "pagination")]
    pub pagination: Pagination,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ListArtifactOverridesResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["artifact_overrides", "pagination"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("artifact_overrides", &self.artifact_overrides)?;
        map.serialize_entry("pagination", &self.pagination)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ListArtifactOverridesResponse {
    pub fn builder() -> ListArtifactOverridesResponseBuilder {
        ListArtifactOverridesResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_5908e8acd4df3730abf090e3";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ListArtifactOverridesResponseBuilder {
    artifact_overrides: Option<Vec<ArtifactOverrideResponse>>,
    pagination: Option<Pagination>,
    extensions: Extensions<JsonValue>,
}
impl ListArtifactOverridesResponseBuilder {
    pub fn artifact_overrides(mut self, value: Vec<ArtifactOverrideResponse>) -> Self {
        self.artifact_overrides = Some(value);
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
    pub fn build(self) -> crate::Result<ListArtifactOverridesResponse> {
        Ok(ListArtifactOverridesResponse {
            artifact_overrides: self
                .artifact_overrides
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
    ) -> crate::Result<ListArtifactOverridesResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ListArtifactOverridesResponse::parse(value, mode)
    }
}
impl fmt::Debug for ListArtifactOverridesResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListArtifactOverridesResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ListArtifactOverridesResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListArtifactOverridesResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_dcbd2dbc2f3cd5f715b37e95`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ListCustomRuleSecurityGroupsResponse {
    #[serde(rename = "pagination")]
    pub pagination: Pagination,
    #[serde(rename = "security_groups")]
    pub security_groups: Vec<CustomRuleSecurityGroup>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ListCustomRuleSecurityGroupsResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["pagination", "security_groups"];
        if self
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
        map.serialize_entry("security_groups", &self.security_groups)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ListCustomRuleSecurityGroupsResponse {
    pub fn builder() -> ListCustomRuleSecurityGroupsResponseBuilder {
        ListCustomRuleSecurityGroupsResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_dcbd2dbc2f3cd5f715b37e95";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ListCustomRuleSecurityGroupsResponseBuilder {
    pagination: Option<Pagination>,
    security_groups: Option<Vec<CustomRuleSecurityGroup>>,
    extensions: Extensions<JsonValue>,
}
impl ListCustomRuleSecurityGroupsResponseBuilder {
    pub fn pagination(mut self, value: Pagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn security_groups(mut self, value: Vec<CustomRuleSecurityGroup>) -> Self {
        self.security_groups = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ListCustomRuleSecurityGroupsResponse> {
        Ok(ListCustomRuleSecurityGroupsResponse {
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            security_groups: self
                .security_groups
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ListCustomRuleSecurityGroupsResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ListCustomRuleSecurityGroupsResponse::parse(value, mode)
    }
}
impl fmt::Debug for ListCustomRuleSecurityGroupsResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListCustomRuleSecurityGroupsResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ListCustomRuleSecurityGroupsResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListCustomRuleSecurityGroupsResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_bf6ed52e882934828f802634`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ListCustomRulesResponse {
    #[serde(rename = "custom_rules")]
    pub custom_rules: Vec<CustomRuleListItem>,
    #[serde(rename = "pagination")]
    pub pagination: Pagination,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ListCustomRulesResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["custom_rules", "pagination"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("custom_rules", &self.custom_rules)?;
        map.serialize_entry("pagination", &self.pagination)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ListCustomRulesResponse {
    pub fn builder() -> ListCustomRulesResponseBuilder {
        ListCustomRulesResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_bf6ed52e882934828f802634";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ListCustomRulesResponseBuilder {
    custom_rules: Option<Vec<CustomRuleListItem>>,
    pagination: Option<Pagination>,
    extensions: Extensions<JsonValue>,
}
impl ListCustomRulesResponseBuilder {
    pub fn custom_rules(mut self, value: Vec<CustomRuleListItem>) -> Self {
        self.custom_rules = Some(value);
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
    pub fn build(self) -> crate::Result<ListCustomRulesResponse> {
        Ok(ListCustomRulesResponse {
            custom_rules: self
                .custom_rules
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
    ) -> crate::Result<ListCustomRulesResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ListCustomRulesResponse::parse(value, mode)
    }
}
impl fmt::Debug for ListCustomRulesResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListCustomRulesResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ListCustomRulesResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListCustomRulesResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_081a8eb31451518bdba28d0b`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ListModelSecurityGroupsResponse {
    #[serde(rename = "pagination")]
    pub pagination: Pagination,
    #[serde(rename = "security_groups")]
    pub security_groups: Vec<ModelSecurityGroupListItem>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ListModelSecurityGroupsResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["pagination", "security_groups"];
        if self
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
        map.serialize_entry("security_groups", &self.security_groups)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ListModelSecurityGroupsResponse {
    pub fn builder() -> ListModelSecurityGroupsResponseBuilder {
        ListModelSecurityGroupsResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_081a8eb31451518bdba28d0b";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ListModelSecurityGroupsResponseBuilder {
    pagination: Option<Pagination>,
    security_groups: Option<Vec<ModelSecurityGroupListItem>>,
    extensions: Extensions<JsonValue>,
}
impl ListModelSecurityGroupsResponseBuilder {
    pub fn pagination(mut self, value: Pagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn security_groups(mut self, value: Vec<ModelSecurityGroupListItem>) -> Self {
        self.security_groups = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ListModelSecurityGroupsResponse> {
        Ok(ListModelSecurityGroupsResponse {
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            security_groups: self
                .security_groups
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ListModelSecurityGroupsResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ListModelSecurityGroupsResponse::parse(value, mode)
    }
}
impl fmt::Debug for ListModelSecurityGroupsResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListModelSecurityGroupsResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ListModelSecurityGroupsResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListModelSecurityGroupsResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_5cf0d6be1e657fd556cda9a9`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ListModelSecurityRuleInstancesResponse {
    #[serde(rename = "pagination")]
    pub pagination: Pagination,
    #[serde(rename = "rule_instances")]
    pub rule_instances: Vec<ModelSecurityRuleInstanceResponse>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ListModelSecurityRuleInstancesResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["pagination", "rule_instances"];
        if self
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
        map.serialize_entry("rule_instances", &self.rule_instances)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ListModelSecurityRuleInstancesResponse {
    pub fn builder() -> ListModelSecurityRuleInstancesResponseBuilder {
        ListModelSecurityRuleInstancesResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_5cf0d6be1e657fd556cda9a9";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ListModelSecurityRuleInstancesResponseBuilder {
    pagination: Option<Pagination>,
    rule_instances: Option<Vec<ModelSecurityRuleInstanceResponse>>,
    extensions: Extensions<JsonValue>,
}
impl ListModelSecurityRuleInstancesResponseBuilder {
    pub fn pagination(mut self, value: Pagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn rule_instances(mut self, value: Vec<ModelSecurityRuleInstanceResponse>) -> Self {
        self.rule_instances = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ListModelSecurityRuleInstancesResponse> {
        Ok(ListModelSecurityRuleInstancesResponse {
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rule_instances: self
                .rule_instances
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ListModelSecurityRuleInstancesResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ListModelSecurityRuleInstancesResponse::parse(value, mode)
    }
}
impl fmt::Debug for ListModelSecurityRuleInstancesResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListModelSecurityRuleInstancesResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ListModelSecurityRuleInstancesResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListModelSecurityRuleInstancesResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_a9be3c2f30f96d85348c166a`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ListModelSecurityRulesResponse {
    #[serde(rename = "pagination")]
    pub pagination: Pagination,
    #[serde(rename = "rules")]
    pub rules: Vec<ModelSecurityRuleListItem>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ListModelSecurityRulesResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["pagination", "rules"];
        if self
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
        map.serialize_entry("rules", &self.rules)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ListModelSecurityRulesResponse {
    pub fn builder() -> ListModelSecurityRulesResponseBuilder {
        ListModelSecurityRulesResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_a9be3c2f30f96d85348c166a";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ListModelSecurityRulesResponseBuilder {
    pagination: Option<Pagination>,
    rules: Option<Vec<ModelSecurityRuleListItem>>,
    extensions: Extensions<JsonValue>,
}
impl ListModelSecurityRulesResponseBuilder {
    pub fn pagination(mut self, value: Pagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn rules(mut self, value: Vec<ModelSecurityRuleListItem>) -> Self {
        self.rules = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ListModelSecurityRulesResponse> {
        Ok(ListModelSecurityRulesResponse {
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rules: self
                .rules
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ListModelSecurityRulesResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ListModelSecurityRulesResponse::parse(value, mode)
    }
}
impl fmt::Debug for ListModelSecurityRulesResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListModelSecurityRulesResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ListModelSecurityRulesResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListModelSecurityRulesResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_965639dc62cca243d66c6a50`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ListSupplyChainSecurityGroupsResponse {
    #[serde(rename = "pagination")]
    pub pagination: Pagination,
    #[serde(rename = "supply_chain_security_groups")]
    pub supply_chain_security_groups: Vec<SupplyChainSecurityGroupListItem>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ListSupplyChainSecurityGroupsResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["pagination", "supply_chain_security_groups"];
        if self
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
        map.serialize_entry(
            "supply_chain_security_groups",
            &self.supply_chain_security_groups,
        )?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ListSupplyChainSecurityGroupsResponse {
    pub fn builder() -> ListSupplyChainSecurityGroupsResponseBuilder {
        ListSupplyChainSecurityGroupsResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_965639dc62cca243d66c6a50";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ListSupplyChainSecurityGroupsResponseBuilder {
    pagination: Option<Pagination>,
    supply_chain_security_groups: Option<Vec<SupplyChainSecurityGroupListItem>>,
    extensions: Extensions<JsonValue>,
}
impl ListSupplyChainSecurityGroupsResponseBuilder {
    pub fn pagination(mut self, value: Pagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn supply_chain_security_groups(
        mut self,
        value: Vec<SupplyChainSecurityGroupListItem>,
    ) -> Self {
        self.supply_chain_security_groups = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ListSupplyChainSecurityGroupsResponse> {
        Ok(ListSupplyChainSecurityGroupsResponse {
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            supply_chain_security_groups: self
                .supply_chain_security_groups
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ListSupplyChainSecurityGroupsResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ListSupplyChainSecurityGroupsResponse::parse(value, mode)
    }
}
impl fmt::Debug for ListSupplyChainSecurityGroupsResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListSupplyChainSecurityGroupsResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ListSupplyChainSecurityGroupsResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListSupplyChainSecurityGroupsResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_d03eb586cfd6f765955fcd8e`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ModelSecurityGroupCreateRequest {
    #[serde(rename = "description", default)]
    pub description: Optional<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "rule_configurations", default)]
    pub rule_configurations: Optional<TypedMap<RuleConfiguration>>,
    #[serde(rename = "source_type")]
    pub source_type: SourceType,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ModelSecurityGroupCreateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["description", "name", "rule_configurations", "source_type"];
        if self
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
        if !self.rule_configurations.is_unset() {
            map.serialize_entry("rule_configurations", &self.rule_configurations)?;
        }
        map.serialize_entry("source_type", &self.source_type)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ModelSecurityGroupCreateRequest {
    pub fn builder() -> ModelSecurityGroupCreateRequestBuilder {
        ModelSecurityGroupCreateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_d03eb586cfd6f765955fcd8e";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ModelSecurityGroupCreateRequestBuilder {
    description: Optional<String>,
    name: Option<String>,
    rule_configurations: Optional<TypedMap<RuleConfiguration>>,
    source_type: Option<SourceType>,
    extensions: Extensions<JsonValue>,
}
impl ModelSecurityGroupCreateRequestBuilder {
    pub fn description(mut self, value: Optional<String>) -> Self {
        self.description = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn rule_configurations(mut self, value: Optional<TypedMap<RuleConfiguration>>) -> Self {
        self.rule_configurations = value;
        self
    }
    pub fn source_type(mut self, value: SourceType) -> Self {
        self.source_type = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ModelSecurityGroupCreateRequest> {
        Ok(ModelSecurityGroupCreateRequest {
            description: self.description,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rule_configurations: self.rule_configurations,
            source_type: self
                .source_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ModelSecurityGroupCreateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ModelSecurityGroupCreateRequest::parse(value, mode)
    }
}
impl fmt::Debug for ModelSecurityGroupCreateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelSecurityGroupCreateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for ModelSecurityGroupCreateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelSecurityGroupCreateRequest([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_d42a54d766ab82a099203952`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ModelSecurityGroupListItem {
    #[serde(rename = "artifact_type", default)]
    pub artifact_type: Optional<SupplyChainArtifactType>,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "description")]
    pub description: String,
    #[serde(rename = "enabled_rule_count", default)]
    pub enabled_rule_count: Optional<FiniteNumber>,
    #[serde(rename = "is_tombstone")]
    pub is_tombstone: bool,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "source_type")]
    pub source_type: SourceType,
    #[serde(rename = "state")]
    pub state: ModelSecurityGroupState,
    #[serde(rename = "tsg_id")]
    pub tsg_id: String,
    #[serde(rename = "updated_at")]
    pub updated_at: String,
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ModelSecurityGroupListItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "artifact_type",
            "created_at",
            "description",
            "enabled_rule_count",
            "is_tombstone",
            "name",
            "source_type",
            "state",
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
        if !self.artifact_type.is_unset() {
            map.serialize_entry("artifact_type", &self.artifact_type)?;
        }
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("description", &self.description)?;
        if !self.enabled_rule_count.is_unset() {
            map.serialize_entry("enabled_rule_count", &self.enabled_rule_count)?;
        }
        map.serialize_entry("is_tombstone", &self.is_tombstone)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("source_type", &self.source_type)?;
        map.serialize_entry("state", &self.state)?;
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("updated_at", &self.updated_at)?;
        map.serialize_entry("uuid", &self.uuid)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ModelSecurityGroupListItem {
    pub fn builder() -> ModelSecurityGroupListItemBuilder {
        ModelSecurityGroupListItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_d42a54d766ab82a099203952";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ModelSecurityGroupListItemBuilder {
    artifact_type: Optional<SupplyChainArtifactType>,
    created_at: Option<String>,
    description: Option<String>,
    enabled_rule_count: Optional<FiniteNumber>,
    is_tombstone: Option<bool>,
    name: Option<String>,
    source_type: Option<SourceType>,
    state: Option<ModelSecurityGroupState>,
    tsg_id: Option<String>,
    updated_at: Option<String>,
    uuid: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl ModelSecurityGroupListItemBuilder {
    pub fn artifact_type(mut self, value: Optional<SupplyChainArtifactType>) -> Self {
        self.artifact_type = value;
        self
    }
    pub fn created_at(mut self, value: String) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    pub fn enabled_rule_count(mut self, value: Optional<FiniteNumber>) -> Self {
        self.enabled_rule_count = value;
        self
    }
    pub fn is_tombstone(mut self, value: bool) -> Self {
        self.is_tombstone = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn source_type(mut self, value: SourceType) -> Self {
        self.source_type = Some(value);
        self
    }
    pub fn state(mut self, value: ModelSecurityGroupState) -> Self {
        self.state = Some(value);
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
    pub fn build(self) -> crate::Result<ModelSecurityGroupListItem> {
        Ok(ModelSecurityGroupListItem {
            artifact_type: self.artifact_type,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            enabled_rule_count: self.enabled_rule_count,
            is_tombstone: self
                .is_tombstone
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            source_type: self
                .source_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            state: self
                .state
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
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ModelSecurityGroupListItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ModelSecurityGroupListItem::parse(value, mode)
    }
}
impl fmt::Debug for ModelSecurityGroupListItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelSecurityGroupListItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for ModelSecurityGroupListItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelSecurityGroupListItem([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_5a202ab14e35d61eb1416c74`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ModelSecurityGroupResponse {
    #[serde(rename = "artifact_type", default)]
    pub artifact_type: Optional<SupplyChainArtifactType>,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "description")]
    pub description: String,
    #[serde(rename = "is_tombstone")]
    pub is_tombstone: bool,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "source_type")]
    pub source_type: SourceType,
    #[serde(rename = "state")]
    pub state: ModelSecurityGroupState,
    #[serde(rename = "tsg_id")]
    pub tsg_id: String,
    #[serde(rename = "updated_at")]
    pub updated_at: String,
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ModelSecurityGroupResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "artifact_type",
            "created_at",
            "description",
            "is_tombstone",
            "name",
            "source_type",
            "state",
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
        if !self.artifact_type.is_unset() {
            map.serialize_entry("artifact_type", &self.artifact_type)?;
        }
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("description", &self.description)?;
        map.serialize_entry("is_tombstone", &self.is_tombstone)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("source_type", &self.source_type)?;
        map.serialize_entry("state", &self.state)?;
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("updated_at", &self.updated_at)?;
        map.serialize_entry("uuid", &self.uuid)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ModelSecurityGroupResponse {
    pub fn builder() -> ModelSecurityGroupResponseBuilder {
        ModelSecurityGroupResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_5a202ab14e35d61eb1416c74";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ModelSecurityGroupResponseBuilder {
    artifact_type: Optional<SupplyChainArtifactType>,
    created_at: Option<String>,
    description: Option<String>,
    is_tombstone: Option<bool>,
    name: Option<String>,
    source_type: Option<SourceType>,
    state: Option<ModelSecurityGroupState>,
    tsg_id: Option<String>,
    updated_at: Option<String>,
    uuid: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl ModelSecurityGroupResponseBuilder {
    pub fn artifact_type(mut self, value: Optional<SupplyChainArtifactType>) -> Self {
        self.artifact_type = value;
        self
    }
    pub fn created_at(mut self, value: String) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    pub fn is_tombstone(mut self, value: bool) -> Self {
        self.is_tombstone = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn source_type(mut self, value: SourceType) -> Self {
        self.source_type = Some(value);
        self
    }
    pub fn state(mut self, value: ModelSecurityGroupState) -> Self {
        self.state = Some(value);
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
    pub fn build(self) -> crate::Result<ModelSecurityGroupResponse> {
        Ok(ModelSecurityGroupResponse {
            artifact_type: self.artifact_type,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            is_tombstone: self
                .is_tombstone
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            source_type: self
                .source_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            state: self
                .state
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
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ModelSecurityGroupResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ModelSecurityGroupResponse::parse(value, mode)
    }
}
impl fmt::Debug for ModelSecurityGroupResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelSecurityGroupResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ModelSecurityGroupResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelSecurityGroupResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_71bbb04772a80a75f4189d35`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ModelSecurityGroupState {
    PENDING,
    ACTIVE,
    Unknown(String),
}
impl ModelSecurityGroupState {
    pub fn as_str(&self) -> &str {
        match self {
            Self::PENDING => "PENDING",
            Self::ACTIVE => "ACTIVE",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for ModelSecurityGroupState {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ModelSecurityGroupState {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "PENDING" => Self::PENDING,
            "ACTIVE" => Self::ACTIVE,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ModelSecurityGroupState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelSecurityGroupState([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_9292360ddc49463761abb0a7`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ModelSecurityGroupUpdateRequest {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ModelSecurityGroupUpdateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["description", "name"];
        if self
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
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ModelSecurityGroupUpdateRequest {
    pub fn builder() -> ModelSecurityGroupUpdateRequestBuilder {
        ModelSecurityGroupUpdateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_9292360ddc49463761abb0a7";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ModelSecurityGroupUpdateRequestBuilder {
    description: Patch<String>,
    name: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl ModelSecurityGroupUpdateRequestBuilder {
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ModelSecurityGroupUpdateRequest> {
        Ok(ModelSecurityGroupUpdateRequest {
            description: self.description,
            name: self.name,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ModelSecurityGroupUpdateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ModelSecurityGroupUpdateRequest::parse(value, mode)
    }
}
impl fmt::Debug for ModelSecurityGroupUpdateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelSecurityGroupUpdateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for ModelSecurityGroupUpdateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelSecurityGroupUpdateRequest([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_848dd856f98b90117c5772a8`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ModelSecurityRuleInstanceResponse {
    #[serde(rename = "created_at", default)]
    pub created_at: Patch<String>,
    #[serde(rename = "created_by", default)]
    pub created_by: Patch<String>,
    #[serde(rename = "custom_rule", default)]
    pub custom_rule: Patch<CustomRuleInstanceSummary>,
    #[serde(rename = "custom_rule_uuid", default)]
    pub custom_rule_uuid: Patch<String>,
    #[serde(rename = "field_values", default)]
    pub field_values: Optional<TypedMap<JsonValue>>,
    #[serde(rename = "rule", default)]
    pub rule: Patch<ModelSecurityRuleResponse>,
    #[serde(rename = "security_group_uuid")]
    pub security_group_uuid: String,
    #[serde(rename = "security_rule_uuid", default)]
    pub security_rule_uuid: Patch<String>,
    #[serde(rename = "state")]
    pub state: RuleState,
    #[serde(rename = "tsg_id")]
    pub tsg_id: String,
    #[serde(rename = "updated_at", default)]
    pub updated_at: Patch<String>,
    #[serde(rename = "updated_by", default)]
    pub updated_by: Patch<String>,
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ModelSecurityRuleInstanceResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "created_at",
            "created_by",
            "custom_rule",
            "custom_rule_uuid",
            "field_values",
            "rule",
            "security_group_uuid",
            "security_rule_uuid",
            "state",
            "tsg_id",
            "updated_at",
            "updated_by",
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
        if !self.created_at.is_unset() {
            map.serialize_entry("created_at", &self.created_at)?;
        }
        if !self.created_by.is_unset() {
            map.serialize_entry("created_by", &self.created_by)?;
        }
        if !self.custom_rule.is_unset() {
            map.serialize_entry("custom_rule", &self.custom_rule)?;
        }
        if !self.custom_rule_uuid.is_unset() {
            map.serialize_entry("custom_rule_uuid", &self.custom_rule_uuid)?;
        }
        if !self.field_values.is_unset() {
            map.serialize_entry("field_values", &self.field_values)?;
        }
        if !self.rule.is_unset() {
            map.serialize_entry("rule", &self.rule)?;
        }
        map.serialize_entry("security_group_uuid", &self.security_group_uuid)?;
        if !self.security_rule_uuid.is_unset() {
            map.serialize_entry("security_rule_uuid", &self.security_rule_uuid)?;
        }
        map.serialize_entry("state", &self.state)?;
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        if !self.updated_at.is_unset() {
            map.serialize_entry("updated_at", &self.updated_at)?;
        }
        if !self.updated_by.is_unset() {
            map.serialize_entry("updated_by", &self.updated_by)?;
        }
        map.serialize_entry("uuid", &self.uuid)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ModelSecurityRuleInstanceResponse {
    pub fn builder() -> ModelSecurityRuleInstanceResponseBuilder {
        ModelSecurityRuleInstanceResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_848dd856f98b90117c5772a8";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ModelSecurityRuleInstanceResponseBuilder {
    created_at: Patch<String>,
    created_by: Patch<String>,
    custom_rule: Patch<CustomRuleInstanceSummary>,
    custom_rule_uuid: Patch<String>,
    field_values: Optional<TypedMap<JsonValue>>,
    rule: Patch<ModelSecurityRuleResponse>,
    security_group_uuid: Option<String>,
    security_rule_uuid: Patch<String>,
    state: Option<RuleState>,
    tsg_id: Option<String>,
    updated_at: Patch<String>,
    updated_by: Patch<String>,
    uuid: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl ModelSecurityRuleInstanceResponseBuilder {
    pub fn created_at(mut self, value: Patch<String>) -> Self {
        self.created_at = value;
        self
    }
    pub fn created_by(mut self, value: Patch<String>) -> Self {
        self.created_by = value;
        self
    }
    pub fn custom_rule(mut self, value: Patch<CustomRuleInstanceSummary>) -> Self {
        self.custom_rule = value;
        self
    }
    pub fn custom_rule_uuid(mut self, value: Patch<String>) -> Self {
        self.custom_rule_uuid = value;
        self
    }
    pub fn field_values(mut self, value: Optional<TypedMap<JsonValue>>) -> Self {
        self.field_values = value;
        self
    }
    pub fn rule(mut self, value: Patch<ModelSecurityRuleResponse>) -> Self {
        self.rule = value;
        self
    }
    pub fn security_group_uuid(mut self, value: String) -> Self {
        self.security_group_uuid = Some(value);
        self
    }
    pub fn security_rule_uuid(mut self, value: Patch<String>) -> Self {
        self.security_rule_uuid = value;
        self
    }
    pub fn state(mut self, value: RuleState) -> Self {
        self.state = Some(value);
        self
    }
    pub fn tsg_id(mut self, value: String) -> Self {
        self.tsg_id = Some(value);
        self
    }
    pub fn updated_at(mut self, value: Patch<String>) -> Self {
        self.updated_at = value;
        self
    }
    pub fn updated_by(mut self, value: Patch<String>) -> Self {
        self.updated_by = value;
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
    pub fn build(self) -> crate::Result<ModelSecurityRuleInstanceResponse> {
        Ok(ModelSecurityRuleInstanceResponse {
            created_at: self.created_at,
            created_by: self.created_by,
            custom_rule: self.custom_rule,
            custom_rule_uuid: self.custom_rule_uuid,
            field_values: self.field_values,
            rule: self.rule,
            security_group_uuid: self
                .security_group_uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            security_rule_uuid: self.security_rule_uuid,
            state: self
                .state
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tsg_id: self
                .tsg_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated_at: self.updated_at,
            updated_by: self.updated_by,
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ModelSecurityRuleInstanceResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ModelSecurityRuleInstanceResponse::parse(value, mode)
    }
}
impl fmt::Debug for ModelSecurityRuleInstanceResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelSecurityRuleInstanceResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ModelSecurityRuleInstanceResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelSecurityRuleInstanceResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_5241252d44e5559ea52f0377`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ModelSecurityRuleInstanceUpdateRequest {
    #[serde(rename = "field_values", default)]
    pub field_values: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "security_group_uuid")]
    pub security_group_uuid: String,
    #[serde(rename = "state", default)]
    pub state: Patch<RuleState>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ModelSecurityRuleInstanceUpdateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["field_values", "security_group_uuid", "state"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.field_values.is_unset() {
            map.serialize_entry("field_values", &self.field_values)?;
        }
        map.serialize_entry("security_group_uuid", &self.security_group_uuid)?;
        if !self.state.is_unset() {
            map.serialize_entry("state", &self.state)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ModelSecurityRuleInstanceUpdateRequest {
    pub fn builder() -> ModelSecurityRuleInstanceUpdateRequestBuilder {
        ModelSecurityRuleInstanceUpdateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_5241252d44e5559ea52f0377";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ModelSecurityRuleInstanceUpdateRequestBuilder {
    field_values: Patch<TypedMap<JsonValue>>,
    security_group_uuid: Option<String>,
    state: Patch<RuleState>,
    extensions: Extensions<JsonValue>,
}
impl ModelSecurityRuleInstanceUpdateRequestBuilder {
    pub fn field_values(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.field_values = value;
        self
    }
    pub fn security_group_uuid(mut self, value: String) -> Self {
        self.security_group_uuid = Some(value);
        self
    }
    pub fn state(mut self, value: Patch<RuleState>) -> Self {
        self.state = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ModelSecurityRuleInstanceUpdateRequest> {
        Ok(ModelSecurityRuleInstanceUpdateRequest {
            field_values: self.field_values,
            security_group_uuid: self
                .security_group_uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            state: self.state,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ModelSecurityRuleInstanceUpdateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ModelSecurityRuleInstanceUpdateRequest::parse(value, mode)
    }
}
impl fmt::Debug for ModelSecurityRuleInstanceUpdateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelSecurityRuleInstanceUpdateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for ModelSecurityRuleInstanceUpdateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelSecurityRuleInstanceUpdateRequest([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_6b1fd92cfd84f0dfc412d006`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ModelSecurityRuleListItem {
    #[serde(rename = "analysis_type")]
    pub analysis_type: AnalysisType,
    #[serde(rename = "artifact_type", default)]
    pub artifact_type: Optional<SupplyChainArtifactType>,
    #[serde(rename = "compatible_sources")]
    pub compatible_sources: Vec<SourceType>,
    #[serde(rename = "constant_values", default)]
    pub constant_values: Optional<TypedMap<JsonValue>>,
    #[serde(rename = "default_state")]
    pub default_state: RuleState,
    #[serde(rename = "default_values", default)]
    pub default_values: Optional<TypedMap<JsonValue>>,
    #[serde(rename = "description")]
    pub description: String,
    #[serde(rename = "editable_fields", default)]
    pub editable_fields: Optional<Vec<RuleEditableField>>,
    #[serde(rename = "enabled_security_group_count", default)]
    pub enabled_security_group_count: Patch<FiniteNumber>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "remediation")]
    pub remediation: RuleRemediation,
    #[serde(rename = "rule_type")]
    pub rule_type: RuleType,
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ModelSecurityRuleListItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "analysis_type",
            "artifact_type",
            "compatible_sources",
            "constant_values",
            "default_state",
            "default_values",
            "description",
            "editable_fields",
            "enabled_security_group_count",
            "name",
            "remediation",
            "rule_type",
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
        map.serialize_entry("analysis_type", &self.analysis_type)?;
        if !self.artifact_type.is_unset() {
            map.serialize_entry("artifact_type", &self.artifact_type)?;
        }
        map.serialize_entry("compatible_sources", &self.compatible_sources)?;
        if !self.constant_values.is_unset() {
            map.serialize_entry("constant_values", &self.constant_values)?;
        }
        map.serialize_entry("default_state", &self.default_state)?;
        if !self.default_values.is_unset() {
            map.serialize_entry("default_values", &self.default_values)?;
        }
        map.serialize_entry("description", &self.description)?;
        if !self.editable_fields.is_unset() {
            map.serialize_entry("editable_fields", &self.editable_fields)?;
        }
        if !self.enabled_security_group_count.is_unset() {
            map.serialize_entry(
                "enabled_security_group_count",
                &self.enabled_security_group_count,
            )?;
        }
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("remediation", &self.remediation)?;
        map.serialize_entry("rule_type", &self.rule_type)?;
        map.serialize_entry("uuid", &self.uuid)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ModelSecurityRuleListItem {
    pub fn builder() -> ModelSecurityRuleListItemBuilder {
        ModelSecurityRuleListItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_6b1fd92cfd84f0dfc412d006";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ModelSecurityRuleListItemBuilder {
    analysis_type: Option<AnalysisType>,
    artifact_type: Optional<SupplyChainArtifactType>,
    compatible_sources: Option<Vec<SourceType>>,
    constant_values: Optional<TypedMap<JsonValue>>,
    default_state: Option<RuleState>,
    default_values: Optional<TypedMap<JsonValue>>,
    description: Option<String>,
    editable_fields: Optional<Vec<RuleEditableField>>,
    enabled_security_group_count: Patch<FiniteNumber>,
    name: Option<String>,
    remediation: Option<RuleRemediation>,
    rule_type: Option<RuleType>,
    uuid: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl ModelSecurityRuleListItemBuilder {
    pub fn analysis_type(mut self, value: AnalysisType) -> Self {
        self.analysis_type = Some(value);
        self
    }
    pub fn artifact_type(mut self, value: Optional<SupplyChainArtifactType>) -> Self {
        self.artifact_type = value;
        self
    }
    pub fn compatible_sources(mut self, value: Vec<SourceType>) -> Self {
        self.compatible_sources = Some(value);
        self
    }
    pub fn constant_values(mut self, value: Optional<TypedMap<JsonValue>>) -> Self {
        self.constant_values = value;
        self
    }
    pub fn default_state(mut self, value: RuleState) -> Self {
        self.default_state = Some(value);
        self
    }
    pub fn default_values(mut self, value: Optional<TypedMap<JsonValue>>) -> Self {
        self.default_values = value;
        self
    }
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    pub fn editable_fields(mut self, value: Optional<Vec<RuleEditableField>>) -> Self {
        self.editable_fields = value;
        self
    }
    pub fn enabled_security_group_count(mut self, value: Patch<FiniteNumber>) -> Self {
        self.enabled_security_group_count = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn remediation(mut self, value: RuleRemediation) -> Self {
        self.remediation = Some(value);
        self
    }
    pub fn rule_type(mut self, value: RuleType) -> Self {
        self.rule_type = Some(value);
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
    pub fn build(self) -> crate::Result<ModelSecurityRuleListItem> {
        Ok(ModelSecurityRuleListItem {
            analysis_type: self
                .analysis_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            artifact_type: self.artifact_type,
            compatible_sources: self
                .compatible_sources
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            constant_values: self.constant_values,
            default_state: self
                .default_state
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            default_values: self.default_values,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            editable_fields: self.editable_fields,
            enabled_security_group_count: self.enabled_security_group_count,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            remediation: self
                .remediation
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rule_type: self
                .rule_type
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
    ) -> crate::Result<ModelSecurityRuleListItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ModelSecurityRuleListItem::parse(value, mode)
    }
}
impl fmt::Debug for ModelSecurityRuleListItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelSecurityRuleListItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for ModelSecurityRuleListItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelSecurityRuleListItem([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_fb62d20aded39acd6b31b972`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ModelSecurityRuleResponse {
    #[serde(rename = "analysis_type")]
    pub analysis_type: AnalysisType,
    #[serde(rename = "artifact_type", default)]
    pub artifact_type: Optional<SupplyChainArtifactType>,
    #[serde(rename = "compatible_sources")]
    pub compatible_sources: Vec<SourceType>,
    #[serde(rename = "constant_values", default)]
    pub constant_values: Optional<TypedMap<JsonValue>>,
    #[serde(rename = "default_state")]
    pub default_state: RuleState,
    #[serde(rename = "default_values", default)]
    pub default_values: Optional<TypedMap<JsonValue>>,
    #[serde(rename = "description")]
    pub description: String,
    #[serde(rename = "editable_fields", default)]
    pub editable_fields: Optional<Vec<RuleEditableField>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "remediation")]
    pub remediation: RuleRemediation,
    #[serde(rename = "rule_type")]
    pub rule_type: RuleType,
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ModelSecurityRuleResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "analysis_type",
            "artifact_type",
            "compatible_sources",
            "constant_values",
            "default_state",
            "default_values",
            "description",
            "editable_fields",
            "name",
            "remediation",
            "rule_type",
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
        map.serialize_entry("analysis_type", &self.analysis_type)?;
        if !self.artifact_type.is_unset() {
            map.serialize_entry("artifact_type", &self.artifact_type)?;
        }
        map.serialize_entry("compatible_sources", &self.compatible_sources)?;
        if !self.constant_values.is_unset() {
            map.serialize_entry("constant_values", &self.constant_values)?;
        }
        map.serialize_entry("default_state", &self.default_state)?;
        if !self.default_values.is_unset() {
            map.serialize_entry("default_values", &self.default_values)?;
        }
        map.serialize_entry("description", &self.description)?;
        if !self.editable_fields.is_unset() {
            map.serialize_entry("editable_fields", &self.editable_fields)?;
        }
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("remediation", &self.remediation)?;
        map.serialize_entry("rule_type", &self.rule_type)?;
        map.serialize_entry("uuid", &self.uuid)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ModelSecurityRuleResponse {
    pub fn builder() -> ModelSecurityRuleResponseBuilder {
        ModelSecurityRuleResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_fb62d20aded39acd6b31b972";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ModelSecurityRuleResponseBuilder {
    analysis_type: Option<AnalysisType>,
    artifact_type: Optional<SupplyChainArtifactType>,
    compatible_sources: Option<Vec<SourceType>>,
    constant_values: Optional<TypedMap<JsonValue>>,
    default_state: Option<RuleState>,
    default_values: Optional<TypedMap<JsonValue>>,
    description: Option<String>,
    editable_fields: Optional<Vec<RuleEditableField>>,
    name: Option<String>,
    remediation: Option<RuleRemediation>,
    rule_type: Option<RuleType>,
    uuid: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl ModelSecurityRuleResponseBuilder {
    pub fn analysis_type(mut self, value: AnalysisType) -> Self {
        self.analysis_type = Some(value);
        self
    }
    pub fn artifact_type(mut self, value: Optional<SupplyChainArtifactType>) -> Self {
        self.artifact_type = value;
        self
    }
    pub fn compatible_sources(mut self, value: Vec<SourceType>) -> Self {
        self.compatible_sources = Some(value);
        self
    }
    pub fn constant_values(mut self, value: Optional<TypedMap<JsonValue>>) -> Self {
        self.constant_values = value;
        self
    }
    pub fn default_state(mut self, value: RuleState) -> Self {
        self.default_state = Some(value);
        self
    }
    pub fn default_values(mut self, value: Optional<TypedMap<JsonValue>>) -> Self {
        self.default_values = value;
        self
    }
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    pub fn editable_fields(mut self, value: Optional<Vec<RuleEditableField>>) -> Self {
        self.editable_fields = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn remediation(mut self, value: RuleRemediation) -> Self {
        self.remediation = Some(value);
        self
    }
    pub fn rule_type(mut self, value: RuleType) -> Self {
        self.rule_type = Some(value);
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
    pub fn build(self) -> crate::Result<ModelSecurityRuleResponse> {
        Ok(ModelSecurityRuleResponse {
            analysis_type: self
                .analysis_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            artifact_type: self.artifact_type,
            compatible_sources: self
                .compatible_sources
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            constant_values: self.constant_values,
            default_state: self
                .default_state
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            default_values: self.default_values,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            editable_fields: self.editable_fields,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            remediation: self
                .remediation
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rule_type: self
                .rule_type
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
    ) -> crate::Result<ModelSecurityRuleResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ModelSecurityRuleResponse::parse(value, mode)
    }
}
impl fmt::Debug for ModelSecurityRuleResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelSecurityRuleResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ModelSecurityRuleResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelSecurityRuleResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_3617eeadd57ae4cf2f97df3a`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum OverrideDecision {
    ALLOW,
    Unknown(String),
}
impl OverrideDecision {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ALLOW => "ALLOW",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for OverrideDecision {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for OverrideDecision {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "ALLOW" => Self::ALLOW,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for OverrideDecision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OverrideDecision([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_c93ba97d3da3b05bb17c1a67`. Validate wire constraints with `validation::parse`.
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
    pub const SCHEMA: &'static str = "s_pan5c22_msm_c93ba97d3da3b05bb17c1a67";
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

/// Native typed contract for vendor schema `s_pan5c22_msm_f269b60ae32c82b7cfe12041`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PyPIAuthResponse {
    #[serde(rename = "expires_at")]
    pub expires_at: String,
    #[serde(rename = "url")]
    pub url: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PyPIAuthResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["expires_at", "url"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("expires_at", &self.expires_at)?;
        map.serialize_entry("url", &self.url)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PyPIAuthResponse {
    pub fn builder() -> PyPIAuthResponseBuilder {
        PyPIAuthResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_f269b60ae32c82b7cfe12041";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PyPIAuthResponseBuilder {
    expires_at: Option<String>,
    url: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl PyPIAuthResponseBuilder {
    pub fn expires_at(mut self, value: String) -> Self {
        self.expires_at = Some(value);
        self
    }
    pub fn url(mut self, value: String) -> Self {
        self.url = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PyPIAuthResponse> {
        Ok(PyPIAuthResponse {
            expires_at: self
                .expires_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            url: self
                .url
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<PyPIAuthResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        PyPIAuthResponse::parse(value, mode)
    }
}
impl fmt::Debug for PyPIAuthResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PyPIAuthResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for PyPIAuthResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PyPIAuthResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_4d0e3ad9bf2939206b7d9438`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RuleConfiguration {
    #[serde(rename = "field_values", default)]
    pub field_values: Optional<TypedMap<JsonValue>>,
    #[serde(rename = "state", default)]
    pub state: Patch<RuleState>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RuleConfiguration {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["field_values", "state"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.field_values.is_unset() {
            map.serialize_entry("field_values", &self.field_values)?;
        }
        if !self.state.is_unset() {
            map.serialize_entry("state", &self.state)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RuleConfiguration {
    pub fn builder() -> RuleConfigurationBuilder {
        RuleConfigurationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_4d0e3ad9bf2939206b7d9438";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct RuleConfigurationBuilder {
    field_values: Optional<TypedMap<JsonValue>>,
    state: Patch<RuleState>,
    extensions: Extensions<JsonValue>,
}
impl RuleConfigurationBuilder {
    pub fn field_values(mut self, value: Optional<TypedMap<JsonValue>>) -> Self {
        self.field_values = value;
        self
    }
    pub fn state(mut self, value: Patch<RuleState>) -> Self {
        self.state = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RuleConfiguration> {
        Ok(RuleConfiguration {
            field_values: self.field_values,
            state: self.state,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<RuleConfiguration> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        RuleConfiguration::parse(value, mode)
    }
}
impl fmt::Debug for RuleConfigurationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleConfigurationBuilder([REDACTED])")
    }
}
impl fmt::Debug for RuleConfiguration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleConfiguration([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_6ccbad1753a669fddf5581f4`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RuleEditableField {
    #[serde(rename = "attribute_name")]
    pub attribute_name: String,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "display_name")]
    pub display_name: String,
    #[serde(rename = "display_type")]
    pub display_type: RuleEditableFieldType,
    #[serde(rename = "dropdown_values", default)]
    pub dropdown_values: Patch<Vec<RuleEditableFieldDropdown>>,
    #[serde(rename = "type")]
    pub r#type: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RuleEditableField {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "attribute_name",
            "description",
            "display_name",
            "display_type",
            "dropdown_values",
            "type",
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
        map.serialize_entry("attribute_name", &self.attribute_name)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        map.serialize_entry("display_name", &self.display_name)?;
        map.serialize_entry("display_type", &self.display_type)?;
        if !self.dropdown_values.is_unset() {
            map.serialize_entry("dropdown_values", &self.dropdown_values)?;
        }
        map.serialize_entry("type", &self.r#type)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RuleEditableField {
    pub fn builder() -> RuleEditableFieldBuilder {
        RuleEditableFieldBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_6ccbad1753a669fddf5581f4";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct RuleEditableFieldBuilder {
    attribute_name: Option<String>,
    description: Patch<String>,
    display_name: Option<String>,
    display_type: Option<RuleEditableFieldType>,
    dropdown_values: Patch<Vec<RuleEditableFieldDropdown>>,
    r#type: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl RuleEditableFieldBuilder {
    pub fn attribute_name(mut self, value: String) -> Self {
        self.attribute_name = Some(value);
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn display_name(mut self, value: String) -> Self {
        self.display_name = Some(value);
        self
    }
    pub fn display_type(mut self, value: RuleEditableFieldType) -> Self {
        self.display_type = Some(value);
        self
    }
    pub fn dropdown_values(mut self, value: Patch<Vec<RuleEditableFieldDropdown>>) -> Self {
        self.dropdown_values = value;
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
    pub fn build(self) -> crate::Result<RuleEditableField> {
        Ok(RuleEditableField {
            attribute_name: self
                .attribute_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            display_name: self
                .display_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            display_type: self
                .display_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            dropdown_values: self.dropdown_values,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<RuleEditableField> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        RuleEditableField::parse(value, mode)
    }
}
impl fmt::Debug for RuleEditableFieldBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleEditableFieldBuilder([REDACTED])")
    }
}
impl fmt::Debug for RuleEditableField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleEditableField([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_e403bdd4d5732321d3ea0f4d`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RuleEditableFieldDropdown {
    #[serde(rename = "label")]
    pub label: String,
    #[serde(rename = "value")]
    pub value: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RuleEditableFieldDropdown {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["label", "value"];
        if self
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
        map.serialize_entry("value", &self.value)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RuleEditableFieldDropdown {
    pub fn builder() -> RuleEditableFieldDropdownBuilder {
        RuleEditableFieldDropdownBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_e403bdd4d5732321d3ea0f4d";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct RuleEditableFieldDropdownBuilder {
    label: Option<String>,
    value: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl RuleEditableFieldDropdownBuilder {
    pub fn label(mut self, value: String) -> Self {
        self.label = Some(value);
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
    pub fn build(self) -> crate::Result<RuleEditableFieldDropdown> {
        Ok(RuleEditableFieldDropdown {
            label: self
                .label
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
    ) -> crate::Result<RuleEditableFieldDropdown> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        RuleEditableFieldDropdown::parse(value, mode)
    }
}
impl fmt::Debug for RuleEditableFieldDropdownBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleEditableFieldDropdownBuilder([REDACTED])")
    }
}
impl fmt::Debug for RuleEditableFieldDropdown {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleEditableFieldDropdown([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_d83ed151b8df6ca998848ede`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RuleEditableFieldType {
    SELECT,
    LIST,
    Unknown(String),
}
impl RuleEditableFieldType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::SELECT => "SELECT",
            Self::LIST => "LIST",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for RuleEditableFieldType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for RuleEditableFieldType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "SELECT" => Self::SELECT,
            "LIST" => Self::LIST,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for RuleEditableFieldType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleEditableFieldType([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_e624f0091481d616250c95f8`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RuleFieldValueKey {
    ApprovedFormats,
    ApprovedLocations,
    ApprovedLicenses,
    DenyOrgs,
    DeniedOrgModels,
    ApprovedOrgModels,
    Unknown(String),
}
impl RuleFieldValueKey {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ApprovedFormats => "approved_formats",
            Self::ApprovedLocations => "approved_locations",
            Self::ApprovedLicenses => "approved_licenses",
            Self::DenyOrgs => "deny_orgs",
            Self::DeniedOrgModels => "denied_org_models",
            Self::ApprovedOrgModels => "approved_org_models",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for RuleFieldValueKey {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for RuleFieldValueKey {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "approved_formats" => Self::ApprovedFormats,
            "approved_locations" => Self::ApprovedLocations,
            "approved_licenses" => Self::ApprovedLicenses,
            "deny_orgs" => Self::DenyOrgs,
            "denied_org_models" => Self::DeniedOrgModels,
            "approved_org_models" => Self::ApprovedOrgModels,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for RuleFieldValueKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleFieldValueKey([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_df7c5dc04c9387e7f872747a`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RuleRemediation {
    #[serde(rename = "description")]
    pub description: String,
    #[serde(rename = "steps")]
    pub steps: Vec<String>,
    #[serde(rename = "url")]
    pub url: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RuleRemediation {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["description", "steps", "url"];
        if self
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
        map.serialize_entry("steps", &self.steps)?;
        map.serialize_entry("url", &self.url)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RuleRemediation {
    pub fn builder() -> RuleRemediationBuilder {
        RuleRemediationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_df7c5dc04c9387e7f872747a";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct RuleRemediationBuilder {
    description: Option<String>,
    steps: Option<Vec<String>>,
    url: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl RuleRemediationBuilder {
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    pub fn steps(mut self, value: Vec<String>) -> Self {
        self.steps = Some(value);
        self
    }
    pub fn url(mut self, value: String) -> Self {
        self.url = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RuleRemediation> {
        Ok(RuleRemediation {
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            steps: self
                .steps
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            url: self
                .url
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<RuleRemediation> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        RuleRemediation::parse(value, mode)
    }
}
impl fmt::Debug for RuleRemediationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleRemediationBuilder([REDACTED])")
    }
}
impl fmt::Debug for RuleRemediation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleRemediation([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_a2834ba0015d0672301509c0`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RuleResultCondition {
    #[serde(rename = "operator")]
    pub operator: RuleResultConditionOperator,
    #[serde(rename = "rule_uuid")]
    pub rule_uuid: String,
    #[serde(rename = "type")]
    pub r#type: RuleResultConditionType,
    #[serde(rename = "value")]
    pub value: RuleResultConditionValue,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RuleResultCondition {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["operator", "rule_uuid", "type", "value"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("operator", &self.operator)?;
        map.serialize_entry("rule_uuid", &self.rule_uuid)?;
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("value", &self.value)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RuleResultCondition {
    pub fn builder() -> RuleResultConditionBuilder {
        RuleResultConditionBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_a2834ba0015d0672301509c0";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct RuleResultConditionBuilder {
    operator: Option<RuleResultConditionOperator>,
    rule_uuid: Option<String>,
    r#type: Option<RuleResultConditionType>,
    value: Option<RuleResultConditionValue>,
    extensions: Extensions<JsonValue>,
}
impl RuleResultConditionBuilder {
    pub fn operator(mut self, value: RuleResultConditionOperator) -> Self {
        self.operator = Some(value);
        self
    }
    pub fn rule_uuid(mut self, value: String) -> Self {
        self.rule_uuid = Some(value);
        self
    }
    pub fn r#type(mut self, value: RuleResultConditionType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn value(mut self, value: RuleResultConditionValue) -> Self {
        self.value = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RuleResultCondition> {
        Ok(RuleResultCondition {
            operator: self
                .operator
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rule_uuid: self
                .rule_uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#type: self
                .r#type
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
    ) -> crate::Result<RuleResultCondition> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        RuleResultCondition::parse(value, mode)
    }
}
impl fmt::Debug for RuleResultConditionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleResultConditionBuilder([REDACTED])")
    }
}
impl fmt::Debug for RuleResultCondition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleResultCondition([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_886f5b29580987d15f8e5cfc`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RuleResultConditionOperator {
    Equals,
}
impl RuleResultConditionOperator {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Equals => "equals",
        }
    }
}
impl Serialize for RuleResultConditionOperator {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for RuleResultConditionOperator {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "equals" => Ok(Self::Equals),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for RuleResultConditionOperator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleResultConditionOperator([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_60534f0125de08bdfd76997f`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RuleResultConditionType {
    RuleResult,
}
impl RuleResultConditionType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::RuleResult => "rule_result",
        }
    }
}
impl Serialize for RuleResultConditionType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for RuleResultConditionType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "rule_result" => Ok(Self::RuleResult),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for RuleResultConditionType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleResultConditionType([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_a14aa62183236ac99350be00`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RuleResultConditionValue {
    PASSED,
    FAILED,
    Unknown(String),
}
impl RuleResultConditionValue {
    pub fn as_str(&self) -> &str {
        match self {
            Self::PASSED => "PASSED",
            Self::FAILED => "FAILED",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for RuleResultConditionValue {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for RuleResultConditionValue {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "PASSED" => Self::PASSED,
            "FAILED" => Self::FAILED,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for RuleResultConditionValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleResultConditionValue([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_31e79f845ca02428876846fc`. Validate wire constraints with `validation::parse`.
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

/// Native typed contract for vendor schema `s_pan5c22_msm_3d3ec99e2a91a93f559d81a6`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RuleType {
    METADATA,
    ARTIFACT,
    Unknown(String),
}
impl RuleType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::METADATA => "METADATA",
            Self::ARTIFACT => "ARTIFACT",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for RuleType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for RuleType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "METADATA" => Self::METADATA,
            "ARTIFACT" => Self::ARTIFACT,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for RuleType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleType([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_b25c30a1d5094f12fd20702f`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ScsgArtifactOperation {
    #[serde(rename = "artifact_sg_uuid", default)]
    pub artifact_sg_uuid: Patch<String>,
    #[serde(rename = "artifact_type")]
    pub artifact_type: ScsgOperationArtifactType,
    #[serde(rename = "operation")]
    pub operation: ScsgOperationType,
    #[serde(rename = "payload", default)]
    pub payload: Patch<ArtifactSecurityGroupCreateRequest>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ScsgArtifactOperation {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["artifact_sg_uuid", "artifact_type", "operation", "payload"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.artifact_sg_uuid.is_unset() {
            map.serialize_entry("artifact_sg_uuid", &self.artifact_sg_uuid)?;
        }
        map.serialize_entry("artifact_type", &self.artifact_type)?;
        map.serialize_entry("operation", &self.operation)?;
        if !self.payload.is_unset() {
            map.serialize_entry("payload", &self.payload)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ScsgArtifactOperation {
    pub fn builder() -> ScsgArtifactOperationBuilder {
        ScsgArtifactOperationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_b25c30a1d5094f12fd20702f";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ScsgArtifactOperationBuilder {
    artifact_sg_uuid: Patch<String>,
    artifact_type: Option<ScsgOperationArtifactType>,
    operation: Option<ScsgOperationType>,
    payload: Patch<ArtifactSecurityGroupCreateRequest>,
    extensions: Extensions<JsonValue>,
}
impl ScsgArtifactOperationBuilder {
    pub fn artifact_sg_uuid(mut self, value: Patch<String>) -> Self {
        self.artifact_sg_uuid = value;
        self
    }
    pub fn artifact_type(mut self, value: ScsgOperationArtifactType) -> Self {
        self.artifact_type = Some(value);
        self
    }
    pub fn operation(mut self, value: ScsgOperationType) -> Self {
        self.operation = Some(value);
        self
    }
    pub fn payload(mut self, value: Patch<ArtifactSecurityGroupCreateRequest>) -> Self {
        self.payload = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ScsgArtifactOperation> {
        Ok(ScsgArtifactOperation {
            artifact_sg_uuid: self.artifact_sg_uuid,
            artifact_type: self
                .artifact_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            operation: self
                .operation
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            payload: self.payload,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ScsgArtifactOperation> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ScsgArtifactOperation::parse(value, mode)
    }
}
impl fmt::Debug for ScsgArtifactOperationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScsgArtifactOperationBuilder([REDACTED])")
    }
}
impl fmt::Debug for ScsgArtifactOperation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScsgArtifactOperation([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_0679cf31d3a8d1db023775e1`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ScsgOperationArtifactType {
    MODEL,
    SKILL,
    Unknown(String),
}
impl ScsgOperationArtifactType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::MODEL => "MODEL",
            Self::SKILL => "SKILL",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for ScsgOperationArtifactType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ScsgOperationArtifactType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "MODEL" => Self::MODEL,
            "SKILL" => Self::SKILL,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ScsgOperationArtifactType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScsgOperationArtifactType([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_8d9b01c10095d1ae0e692cf3`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ScsgOperationType {
    CREATE,
    UPDATE,
    DELETE,
    Unknown(String),
}
impl ScsgOperationType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::CREATE => "CREATE",
            Self::UPDATE => "UPDATE",
            Self::DELETE => "DELETE",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for ScsgOperationType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ScsgOperationType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "CREATE" => Self::CREATE,
            "UPDATE" => Self::UPDATE,
            "DELETE" => Self::DELETE,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ScsgOperationType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScsgOperationType([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_56dc21876303a414b8a2f61a`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ScsgRuleInstanceListResponse {
    #[serde(rename = "pagination")]
    pub pagination: Pagination,
    #[serde(rename = "rule_instances")]
    pub rule_instances: Vec<ScsgRuleInstanceResponse>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ScsgRuleInstanceListResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["pagination", "rule_instances"];
        if self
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
        map.serialize_entry("rule_instances", &self.rule_instances)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ScsgRuleInstanceListResponse {
    pub fn builder() -> ScsgRuleInstanceListResponseBuilder {
        ScsgRuleInstanceListResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_56dc21876303a414b8a2f61a";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ScsgRuleInstanceListResponseBuilder {
    pagination: Option<Pagination>,
    rule_instances: Option<Vec<ScsgRuleInstanceResponse>>,
    extensions: Extensions<JsonValue>,
}
impl ScsgRuleInstanceListResponseBuilder {
    pub fn pagination(mut self, value: Pagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn rule_instances(mut self, value: Vec<ScsgRuleInstanceResponse>) -> Self {
        self.rule_instances = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ScsgRuleInstanceListResponse> {
        Ok(ScsgRuleInstanceListResponse {
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rule_instances: self
                .rule_instances
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ScsgRuleInstanceListResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ScsgRuleInstanceListResponse::parse(value, mode)
    }
}
impl fmt::Debug for ScsgRuleInstanceListResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScsgRuleInstanceListResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ScsgRuleInstanceListResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScsgRuleInstanceListResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_6c7042cbcaa31a2bb77606b3`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ScsgRuleInstancePatchItem {
    #[serde(rename = "field_values", default)]
    pub field_values: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "state", default)]
    pub state: Patch<RuleState>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ScsgRuleInstancePatchItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["field_values", "state"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.field_values.is_unset() {
            map.serialize_entry("field_values", &self.field_values)?;
        }
        if !self.state.is_unset() {
            map.serialize_entry("state", &self.state)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ScsgRuleInstancePatchItem {
    pub fn builder() -> ScsgRuleInstancePatchItemBuilder {
        ScsgRuleInstancePatchItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_6c7042cbcaa31a2bb77606b3";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ScsgRuleInstancePatchItemBuilder {
    field_values: Patch<TypedMap<JsonValue>>,
    state: Patch<RuleState>,
    extensions: Extensions<JsonValue>,
}
impl ScsgRuleInstancePatchItemBuilder {
    pub fn field_values(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.field_values = value;
        self
    }
    pub fn state(mut self, value: Patch<RuleState>) -> Self {
        self.state = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ScsgRuleInstancePatchItem> {
        Ok(ScsgRuleInstancePatchItem {
            field_values: self.field_values,
            state: self.state,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ScsgRuleInstancePatchItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ScsgRuleInstancePatchItem::parse(value, mode)
    }
}
impl fmt::Debug for ScsgRuleInstancePatchItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScsgRuleInstancePatchItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for ScsgRuleInstancePatchItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScsgRuleInstancePatchItem([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_dc3865d753d18c2fe213679a`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ScsgRuleInstanceResponse {
    #[serde(rename = "artifact_type")]
    pub artifact_type: SupplyChainArtifactType,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "created_by", default)]
    pub created_by: Patch<String>,
    #[serde(rename = "custom_rule", default)]
    pub custom_rule: Patch<CustomRuleInstanceSummary>,
    #[serde(rename = "custom_rule_uuid", default)]
    pub custom_rule_uuid: Patch<String>,
    #[serde(rename = "field_values", default)]
    pub field_values: Optional<TypedMap<JsonValue>>,
    #[serde(rename = "rule", default)]
    pub rule: Patch<ModelSecurityRuleResponse>,
    #[serde(rename = "security_group_uuid")]
    pub security_group_uuid: String,
    #[serde(rename = "security_rule_uuid", default)]
    pub security_rule_uuid: Patch<String>,
    #[serde(rename = "state")]
    pub state: RuleState,
    #[serde(rename = "tsg_id")]
    pub tsg_id: String,
    #[serde(rename = "updated_at")]
    pub updated_at: String,
    #[serde(rename = "updated_by", default)]
    pub updated_by: Patch<String>,
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ScsgRuleInstanceResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "artifact_type",
            "created_at",
            "created_by",
            "custom_rule",
            "custom_rule_uuid",
            "field_values",
            "rule",
            "security_group_uuid",
            "security_rule_uuid",
            "state",
            "tsg_id",
            "updated_at",
            "updated_by",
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
        map.serialize_entry("artifact_type", &self.artifact_type)?;
        map.serialize_entry("created_at", &self.created_at)?;
        if !self.created_by.is_unset() {
            map.serialize_entry("created_by", &self.created_by)?;
        }
        if !self.custom_rule.is_unset() {
            map.serialize_entry("custom_rule", &self.custom_rule)?;
        }
        if !self.custom_rule_uuid.is_unset() {
            map.serialize_entry("custom_rule_uuid", &self.custom_rule_uuid)?;
        }
        if !self.field_values.is_unset() {
            map.serialize_entry("field_values", &self.field_values)?;
        }
        if !self.rule.is_unset() {
            map.serialize_entry("rule", &self.rule)?;
        }
        map.serialize_entry("security_group_uuid", &self.security_group_uuid)?;
        if !self.security_rule_uuid.is_unset() {
            map.serialize_entry("security_rule_uuid", &self.security_rule_uuid)?;
        }
        map.serialize_entry("state", &self.state)?;
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("updated_at", &self.updated_at)?;
        if !self.updated_by.is_unset() {
            map.serialize_entry("updated_by", &self.updated_by)?;
        }
        map.serialize_entry("uuid", &self.uuid)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ScsgRuleInstanceResponse {
    pub fn builder() -> ScsgRuleInstanceResponseBuilder {
        ScsgRuleInstanceResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_dc3865d753d18c2fe213679a";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ScsgRuleInstanceResponseBuilder {
    artifact_type: Option<SupplyChainArtifactType>,
    created_at: Option<String>,
    created_by: Patch<String>,
    custom_rule: Patch<CustomRuleInstanceSummary>,
    custom_rule_uuid: Patch<String>,
    field_values: Optional<TypedMap<JsonValue>>,
    rule: Patch<ModelSecurityRuleResponse>,
    security_group_uuid: Option<String>,
    security_rule_uuid: Patch<String>,
    state: Option<RuleState>,
    tsg_id: Option<String>,
    updated_at: Option<String>,
    updated_by: Patch<String>,
    uuid: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl ScsgRuleInstanceResponseBuilder {
    pub fn artifact_type(mut self, value: SupplyChainArtifactType) -> Self {
        self.artifact_type = Some(value);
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
    pub fn custom_rule(mut self, value: Patch<CustomRuleInstanceSummary>) -> Self {
        self.custom_rule = value;
        self
    }
    pub fn custom_rule_uuid(mut self, value: Patch<String>) -> Self {
        self.custom_rule_uuid = value;
        self
    }
    pub fn field_values(mut self, value: Optional<TypedMap<JsonValue>>) -> Self {
        self.field_values = value;
        self
    }
    pub fn rule(mut self, value: Patch<ModelSecurityRuleResponse>) -> Self {
        self.rule = value;
        self
    }
    pub fn security_group_uuid(mut self, value: String) -> Self {
        self.security_group_uuid = Some(value);
        self
    }
    pub fn security_rule_uuid(mut self, value: Patch<String>) -> Self {
        self.security_rule_uuid = value;
        self
    }
    pub fn state(mut self, value: RuleState) -> Self {
        self.state = Some(value);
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
    pub fn updated_by(mut self, value: Patch<String>) -> Self {
        self.updated_by = value;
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
    pub fn build(self) -> crate::Result<ScsgRuleInstanceResponse> {
        Ok(ScsgRuleInstanceResponse {
            artifact_type: self
                .artifact_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_by: self.created_by,
            custom_rule: self.custom_rule,
            custom_rule_uuid: self.custom_rule_uuid,
            field_values: self.field_values,
            rule: self.rule,
            security_group_uuid: self
                .security_group_uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            security_rule_uuid: self.security_rule_uuid,
            state: self
                .state
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tsg_id: self
                .tsg_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated_by: self.updated_by,
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ScsgRuleInstanceResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ScsgRuleInstanceResponse::parse(value, mode)
    }
}
impl fmt::Debug for ScsgRuleInstanceResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScsgRuleInstanceResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ScsgRuleInstanceResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScsgRuleInstanceResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_ecd988b2e45aea32a4b3fe81`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ScsgRuleInstancesBulkPatchRequest {
    #[serde(rename = "rule_instances")]
    pub rule_instances: TypedMap<ScsgRuleInstancePatchItem>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ScsgRuleInstancesBulkPatchRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["rule_instances"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("rule_instances", &self.rule_instances)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ScsgRuleInstancesBulkPatchRequest {
    pub fn builder() -> ScsgRuleInstancesBulkPatchRequestBuilder {
        ScsgRuleInstancesBulkPatchRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_ecd988b2e45aea32a4b3fe81";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ScsgRuleInstancesBulkPatchRequestBuilder {
    rule_instances: Option<TypedMap<ScsgRuleInstancePatchItem>>,
    extensions: Extensions<JsonValue>,
}
impl ScsgRuleInstancesBulkPatchRequestBuilder {
    pub fn rule_instances(mut self, value: TypedMap<ScsgRuleInstancePatchItem>) -> Self {
        self.rule_instances = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ScsgRuleInstancesBulkPatchRequest> {
        Ok(ScsgRuleInstancesBulkPatchRequest {
            rule_instances: self
                .rule_instances
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ScsgRuleInstancesBulkPatchRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ScsgRuleInstancesBulkPatchRequest::parse(value, mode)
    }
}
impl fmt::Debug for ScsgRuleInstancesBulkPatchRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScsgRuleInstancesBulkPatchRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for ScsgRuleInstancesBulkPatchRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScsgRuleInstancesBulkPatchRequest([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_580423693001eac08cc6fbf7`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ScsgRuleInstancesBulkPatchResponse {
    #[serde(rename = "rule_instances")]
    pub rule_instances: Vec<ScsgRuleInstanceResponse>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ScsgRuleInstancesBulkPatchResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["rule_instances"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("rule_instances", &self.rule_instances)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ScsgRuleInstancesBulkPatchResponse {
    pub fn builder() -> ScsgRuleInstancesBulkPatchResponseBuilder {
        ScsgRuleInstancesBulkPatchResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_580423693001eac08cc6fbf7";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ScsgRuleInstancesBulkPatchResponseBuilder {
    rule_instances: Option<Vec<ScsgRuleInstanceResponse>>,
    extensions: Extensions<JsonValue>,
}
impl ScsgRuleInstancesBulkPatchResponseBuilder {
    pub fn rule_instances(mut self, value: Vec<ScsgRuleInstanceResponse>) -> Self {
        self.rule_instances = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ScsgRuleInstancesBulkPatchResponse> {
        Ok(ScsgRuleInstancesBulkPatchResponse {
            rule_instances: self
                .rule_instances
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ScsgRuleInstancesBulkPatchResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ScsgRuleInstancesBulkPatchResponse::parse(value, mode)
    }
}
impl fmt::Debug for ScsgRuleInstancesBulkPatchResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScsgRuleInstancesBulkPatchResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ScsgRuleInstancesBulkPatchResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScsgRuleInstancesBulkPatchResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_9e600f62e1d7bbdf5a121a88`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SnapshotVersion {
    #[serde(rename = "generation")]
    pub generation: FiniteNumber,
    #[serde(rename = "timestamp")]
    pub timestamp: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SnapshotVersion {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["generation", "timestamp"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("generation", &self.generation)?;
        map.serialize_entry("timestamp", &self.timestamp)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SnapshotVersion {
    pub fn builder() -> SnapshotVersionBuilder {
        SnapshotVersionBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_9e600f62e1d7bbdf5a121a88";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct SnapshotVersionBuilder {
    generation: Option<FiniteNumber>,
    timestamp: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl SnapshotVersionBuilder {
    pub fn generation(mut self, value: FiniteNumber) -> Self {
        self.generation = Some(value);
        self
    }
    pub fn timestamp(mut self, value: String) -> Self {
        self.timestamp = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SnapshotVersion> {
        Ok(SnapshotVersion {
            generation: self
                .generation
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            timestamp: self
                .timestamp
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<SnapshotVersion> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        SnapshotVersion::parse(value, mode)
    }
}
impl fmt::Debug for SnapshotVersionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SnapshotVersionBuilder([REDACTED])")
    }
}
impl fmt::Debug for SnapshotVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SnapshotVersion([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_004ffad62f712a5be6e3a0c1`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SnapshotVersionListResponse {
    #[serde(rename = "pagination")]
    pub pagination: CursorPagination,
    #[serde(rename = "versions")]
    pub versions: Vec<SnapshotVersion>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SnapshotVersionListResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["pagination", "versions"];
        if self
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
        map.serialize_entry("versions", &self.versions)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SnapshotVersionListResponse {
    pub fn builder() -> SnapshotVersionListResponseBuilder {
        SnapshotVersionListResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_004ffad62f712a5be6e3a0c1";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct SnapshotVersionListResponseBuilder {
    pagination: Option<CursorPagination>,
    versions: Option<Vec<SnapshotVersion>>,
    extensions: Extensions<JsonValue>,
}
impl SnapshotVersionListResponseBuilder {
    pub fn pagination(mut self, value: CursorPagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn versions(mut self, value: Vec<SnapshotVersion>) -> Self {
        self.versions = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SnapshotVersionListResponse> {
        Ok(SnapshotVersionListResponse {
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            versions: self
                .versions
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<SnapshotVersionListResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        SnapshotVersionListResponse::parse(value, mode)
    }
}
impl fmt::Debug for SnapshotVersionListResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SnapshotVersionListResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for SnapshotVersionListResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SnapshotVersionListResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_339a4663ea713e78fb2eb94a`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SortByArtifactOverrideField {
    ArtifactName,
    TrustedBy,
    CreatedAt,
    Unknown(String),
}
impl SortByArtifactOverrideField {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ArtifactName => "artifact_name",
            Self::TrustedBy => "trusted_by",
            Self::CreatedAt => "created_at",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for SortByArtifactOverrideField {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for SortByArtifactOverrideField {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "artifact_name" => Self::ArtifactName,
            "trusted_by" => Self::TrustedBy,
            "created_at" => Self::CreatedAt,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for SortByArtifactOverrideField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SortByArtifactOverrideField([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_811a366388a660b22baa4dda`. Validate wire constraints with `validation::parse`.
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

/// Native typed contract for vendor schema `s_pan5c22_msm_fbe152dba527bc36e4942731`. Validate wire constraints with `validation::parse`.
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

/// Native typed contract for vendor schema `s_pan5c22_msm_30a5a1af01c415899059be3e`. Validate wire constraints with `validation::parse`.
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

/// Native typed contract for vendor schema `s_pan5c22_msm_2c8ba89d490c58f43d33bdbf`. Validate wire constraints with `validation::parse`.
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

/// Native typed contract for vendor schema `s_pan5c22_msm_4de78eb20dc1d478ba427760`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SupplyChainArtifactType {
    MODEL,
    SKILL,
    Unknown(String),
}
impl SupplyChainArtifactType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::MODEL => "MODEL",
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
            "MODEL" => Self::MODEL,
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

/// Native typed contract for vendor schema `s_pan5c22_msm_22078a3eb41325f30c64e2ec`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SupplyChainSecurityGroupCreateRequest {
    #[serde(rename = "description", default)]
    pub description: Optional<String>,
    #[serde(rename = "model_security_groups", default)]
    pub model_security_groups: Patch<Vec<ArtifactSecurityGroupCreateRequest>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "skill_security_groups", default)]
    pub skill_security_groups: Patch<Vec<ArtifactSecurityGroupCreateRequest>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SupplyChainSecurityGroupCreateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "model_security_groups",
            "name",
            "skill_security_groups",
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
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.model_security_groups.is_unset() {
            map.serialize_entry("model_security_groups", &self.model_security_groups)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.skill_security_groups.is_unset() {
            map.serialize_entry("skill_security_groups", &self.skill_security_groups)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SupplyChainSecurityGroupCreateRequest {
    pub fn builder() -> SupplyChainSecurityGroupCreateRequestBuilder {
        SupplyChainSecurityGroupCreateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_22078a3eb41325f30c64e2ec";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct SupplyChainSecurityGroupCreateRequestBuilder {
    description: Optional<String>,
    model_security_groups: Patch<Vec<ArtifactSecurityGroupCreateRequest>>,
    name: Option<String>,
    skill_security_groups: Patch<Vec<ArtifactSecurityGroupCreateRequest>>,
    extensions: Extensions<JsonValue>,
}
impl SupplyChainSecurityGroupCreateRequestBuilder {
    pub fn description(mut self, value: Optional<String>) -> Self {
        self.description = value;
        self
    }
    pub fn model_security_groups(
        mut self,
        value: Patch<Vec<ArtifactSecurityGroupCreateRequest>>,
    ) -> Self {
        self.model_security_groups = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn skill_security_groups(
        mut self,
        value: Patch<Vec<ArtifactSecurityGroupCreateRequest>>,
    ) -> Self {
        self.skill_security_groups = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SupplyChainSecurityGroupCreateRequest> {
        Ok(SupplyChainSecurityGroupCreateRequest {
            description: self.description,
            model_security_groups: self.model_security_groups,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            skill_security_groups: self.skill_security_groups,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<SupplyChainSecurityGroupCreateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        SupplyChainSecurityGroupCreateRequest::parse(value, mode)
    }
}
impl fmt::Debug for SupplyChainSecurityGroupCreateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SupplyChainSecurityGroupCreateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for SupplyChainSecurityGroupCreateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SupplyChainSecurityGroupCreateRequest([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_8ab65d154b5ee2dc51f18975`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SupplyChainSecurityGroupListItem {
    #[serde(rename = "artifact_sg_count", default)]
    pub artifact_sg_count: Optional<FiniteNumber>,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "description")]
    pub description: String,
    #[serde(rename = "enabled_model_rule_count", default)]
    pub enabled_model_rule_count: Optional<FiniteNumber>,
    #[serde(rename = "enabled_skill_rule_count", default)]
    pub enabled_skill_rule_count: Optional<FiniteNumber>,
    #[serde(rename = "is_tombstone")]
    pub is_tombstone: bool,
    #[serde(rename = "model_source_types", default)]
    pub model_source_types: Optional<Vec<SourceType>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "state")]
    pub state: ModelSecurityGroupState,
    #[serde(rename = "total_model_rule_count", default)]
    pub total_model_rule_count: Optional<FiniteNumber>,
    #[serde(rename = "total_skill_rule_count", default)]
    pub total_skill_rule_count: Optional<FiniteNumber>,
    #[serde(rename = "tsg_id")]
    pub tsg_id: String,
    #[serde(rename = "updated_at")]
    pub updated_at: String,
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(rename = "version")]
    pub version: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SupplyChainSecurityGroupListItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "artifact_sg_count",
            "created_at",
            "description",
            "enabled_model_rule_count",
            "enabled_skill_rule_count",
            "is_tombstone",
            "model_source_types",
            "name",
            "state",
            "total_model_rule_count",
            "total_skill_rule_count",
            "tsg_id",
            "updated_at",
            "uuid",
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
        if !self.artifact_sg_count.is_unset() {
            map.serialize_entry("artifact_sg_count", &self.artifact_sg_count)?;
        }
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("description", &self.description)?;
        if !self.enabled_model_rule_count.is_unset() {
            map.serialize_entry("enabled_model_rule_count", &self.enabled_model_rule_count)?;
        }
        if !self.enabled_skill_rule_count.is_unset() {
            map.serialize_entry("enabled_skill_rule_count", &self.enabled_skill_rule_count)?;
        }
        map.serialize_entry("is_tombstone", &self.is_tombstone)?;
        if !self.model_source_types.is_unset() {
            map.serialize_entry("model_source_types", &self.model_source_types)?;
        }
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("state", &self.state)?;
        if !self.total_model_rule_count.is_unset() {
            map.serialize_entry("total_model_rule_count", &self.total_model_rule_count)?;
        }
        if !self.total_skill_rule_count.is_unset() {
            map.serialize_entry("total_skill_rule_count", &self.total_skill_rule_count)?;
        }
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("updated_at", &self.updated_at)?;
        map.serialize_entry("uuid", &self.uuid)?;
        map.serialize_entry("version", &self.version)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SupplyChainSecurityGroupListItem {
    pub fn builder() -> SupplyChainSecurityGroupListItemBuilder {
        SupplyChainSecurityGroupListItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_8ab65d154b5ee2dc51f18975";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct SupplyChainSecurityGroupListItemBuilder {
    artifact_sg_count: Optional<FiniteNumber>,
    created_at: Option<String>,
    description: Option<String>,
    enabled_model_rule_count: Optional<FiniteNumber>,
    enabled_skill_rule_count: Optional<FiniteNumber>,
    is_tombstone: Option<bool>,
    model_source_types: Optional<Vec<SourceType>>,
    name: Option<String>,
    state: Option<ModelSecurityGroupState>,
    total_model_rule_count: Optional<FiniteNumber>,
    total_skill_rule_count: Optional<FiniteNumber>,
    tsg_id: Option<String>,
    updated_at: Option<String>,
    uuid: Option<String>,
    version: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl SupplyChainSecurityGroupListItemBuilder {
    pub fn artifact_sg_count(mut self, value: Optional<FiniteNumber>) -> Self {
        self.artifact_sg_count = value;
        self
    }
    pub fn created_at(mut self, value: String) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    pub fn enabled_model_rule_count(mut self, value: Optional<FiniteNumber>) -> Self {
        self.enabled_model_rule_count = value;
        self
    }
    pub fn enabled_skill_rule_count(mut self, value: Optional<FiniteNumber>) -> Self {
        self.enabled_skill_rule_count = value;
        self
    }
    pub fn is_tombstone(mut self, value: bool) -> Self {
        self.is_tombstone = Some(value);
        self
    }
    pub fn model_source_types(mut self, value: Optional<Vec<SourceType>>) -> Self {
        self.model_source_types = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn state(mut self, value: ModelSecurityGroupState) -> Self {
        self.state = Some(value);
        self
    }
    pub fn total_model_rule_count(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total_model_rule_count = value;
        self
    }
    pub fn total_skill_rule_count(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total_skill_rule_count = value;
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
    pub fn version(mut self, value: FiniteNumber) -> Self {
        self.version = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SupplyChainSecurityGroupListItem> {
        Ok(SupplyChainSecurityGroupListItem {
            artifact_sg_count: self.artifact_sg_count,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            enabled_model_rule_count: self.enabled_model_rule_count,
            enabled_skill_rule_count: self.enabled_skill_rule_count,
            is_tombstone: self
                .is_tombstone
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            model_source_types: self.model_source_types,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            state: self
                .state
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total_model_rule_count: self.total_model_rule_count,
            total_skill_rule_count: self.total_skill_rule_count,
            tsg_id: self
                .tsg_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            version: self
                .version
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<SupplyChainSecurityGroupListItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        SupplyChainSecurityGroupListItem::parse(value, mode)
    }
}
impl fmt::Debug for SupplyChainSecurityGroupListItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SupplyChainSecurityGroupListItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for SupplyChainSecurityGroupListItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SupplyChainSecurityGroupListItem([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_c7f69cfc2683817b71c4106f`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SupplyChainSecurityGroupPatchRequest {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "operations", default)]
    pub operations: Patch<Vec<ScsgArtifactOperation>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SupplyChainSecurityGroupPatchRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["description", "name", "operations"];
        if self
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
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.operations.is_unset() {
            map.serialize_entry("operations", &self.operations)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SupplyChainSecurityGroupPatchRequest {
    pub fn builder() -> SupplyChainSecurityGroupPatchRequestBuilder {
        SupplyChainSecurityGroupPatchRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_c7f69cfc2683817b71c4106f";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct SupplyChainSecurityGroupPatchRequestBuilder {
    description: Patch<String>,
    name: Patch<String>,
    operations: Patch<Vec<ScsgArtifactOperation>>,
    extensions: Extensions<JsonValue>,
}
impl SupplyChainSecurityGroupPatchRequestBuilder {
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn operations(mut self, value: Patch<Vec<ScsgArtifactOperation>>) -> Self {
        self.operations = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SupplyChainSecurityGroupPatchRequest> {
        Ok(SupplyChainSecurityGroupPatchRequest {
            description: self.description,
            name: self.name,
            operations: self.operations,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<SupplyChainSecurityGroupPatchRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        SupplyChainSecurityGroupPatchRequest::parse(value, mode)
    }
}
impl fmt::Debug for SupplyChainSecurityGroupPatchRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SupplyChainSecurityGroupPatchRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for SupplyChainSecurityGroupPatchRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SupplyChainSecurityGroupPatchRequest([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_8a799d74fde0081279e9e480`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SupplyChainSecurityGroupResponse {
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "description")]
    pub description: String,
    #[serde(rename = "is_tombstone")]
    pub is_tombstone: bool,
    #[serde(rename = "model_security_groups", default)]
    pub model_security_groups: Optional<Vec<ArtifactSGSummary>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "skill_security_groups", default)]
    pub skill_security_groups: Optional<Vec<ArtifactSGSummary>>,
    #[serde(rename = "state")]
    pub state: ModelSecurityGroupState,
    #[serde(rename = "tsg_id")]
    pub tsg_id: String,
    #[serde(rename = "updated_at")]
    pub updated_at: String,
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(rename = "version")]
    pub version: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SupplyChainSecurityGroupResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "created_at",
            "description",
            "is_tombstone",
            "model_security_groups",
            "name",
            "skill_security_groups",
            "state",
            "tsg_id",
            "updated_at",
            "uuid",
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
        map.serialize_entry("description", &self.description)?;
        map.serialize_entry("is_tombstone", &self.is_tombstone)?;
        if !self.model_security_groups.is_unset() {
            map.serialize_entry("model_security_groups", &self.model_security_groups)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.skill_security_groups.is_unset() {
            map.serialize_entry("skill_security_groups", &self.skill_security_groups)?;
        }
        map.serialize_entry("state", &self.state)?;
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("updated_at", &self.updated_at)?;
        map.serialize_entry("uuid", &self.uuid)?;
        map.serialize_entry("version", &self.version)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SupplyChainSecurityGroupResponse {
    pub fn builder() -> SupplyChainSecurityGroupResponseBuilder {
        SupplyChainSecurityGroupResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_msm_8a799d74fde0081279e9e480";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct SupplyChainSecurityGroupResponseBuilder {
    created_at: Option<String>,
    description: Option<String>,
    is_tombstone: Option<bool>,
    model_security_groups: Optional<Vec<ArtifactSGSummary>>,
    name: Option<String>,
    skill_security_groups: Optional<Vec<ArtifactSGSummary>>,
    state: Option<ModelSecurityGroupState>,
    tsg_id: Option<String>,
    updated_at: Option<String>,
    uuid: Option<String>,
    version: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl SupplyChainSecurityGroupResponseBuilder {
    pub fn created_at(mut self, value: String) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    pub fn is_tombstone(mut self, value: bool) -> Self {
        self.is_tombstone = Some(value);
        self
    }
    pub fn model_security_groups(mut self, value: Optional<Vec<ArtifactSGSummary>>) -> Self {
        self.model_security_groups = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn skill_security_groups(mut self, value: Optional<Vec<ArtifactSGSummary>>) -> Self {
        self.skill_security_groups = value;
        self
    }
    pub fn state(mut self, value: ModelSecurityGroupState) -> Self {
        self.state = Some(value);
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
    pub fn version(mut self, value: FiniteNumber) -> Self {
        self.version = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SupplyChainSecurityGroupResponse> {
        Ok(SupplyChainSecurityGroupResponse {
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            is_tombstone: self
                .is_tombstone
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            model_security_groups: self.model_security_groups,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            skill_security_groups: self.skill_security_groups,
            state: self
                .state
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
            version: self
                .version
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<SupplyChainSecurityGroupResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        SupplyChainSecurityGroupResponse::parse(value, mode)
    }
}
impl fmt::Debug for SupplyChainSecurityGroupResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SupplyChainSecurityGroupResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for SupplyChainSecurityGroupResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SupplyChainSecurityGroupResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_msm_329bdfca5421aed70d6593b7`. Validate wire constraints with `validation::parse`.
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
    pub const SCHEMA: &'static str = "s_pan5c22_msm_329bdfca5421aed70d6593b7";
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

/// Native typed contract for vendor schema `s_pan5c22_msm_b5ca96537d2c6e4dd8bdbb13`. Validate wire constraints with `validation::parse`.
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

/// Native typed contract for vendor schema `s_pan5c22_msm_97e5d58d5e325d9a81aa84a6`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize)]
#[serde(transparent)]
pub struct ValidationErrorLocItemVariant2(FiniteNumber);
impl ValidationErrorLocItemVariant2 {
    pub fn new(value: FiniteNumber) -> crate::Result<Self> {
        crate::validation::parse(
            "s_pan5c22_msm_97e5d58d5e325d9a81aa84a6",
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
