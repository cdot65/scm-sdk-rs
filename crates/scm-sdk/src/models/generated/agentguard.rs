//! Generated native models. Regenerate with tools/generate_models.py.
#![allow(clippy::large_enum_variant)]
#![allow(unused_imports)]
use super::support::*;
use super::*;
use crate::data::{FiniteNumber, JsonObject, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract for frozen schema `s000191`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AgentGuardPageOptions {
    #[serde(rename = "skip", default)]
    pub skip: Optional<FiniteNumber>,
    #[serde(rename = "limit", default)]
    pub limit: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AgentGuardPageOptions {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["skip", "limit"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.skip.is_unset() {
            map.serialize_entry("skip", &self.skip)?;
        }
        if !self.limit.is_unset() {
            map.serialize_entry("limit", &self.limit)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AgentGuardPageOptions {
    pub fn builder() -> AgentGuardPageOptionsBuilder {
        AgentGuardPageOptionsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000191";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AgentGuardPageOptionsBuilder {
    skip: Optional<FiniteNumber>,
    limit: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl AgentGuardPageOptionsBuilder {
    pub fn skip(mut self, value: Optional<FiniteNumber>) -> Self {
        self.skip = value;
        self
    }
    pub fn limit(mut self, value: Optional<FiniteNumber>) -> Self {
        self.limit = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AgentGuardPageOptions> {
        Ok(AgentGuardPageOptions {
            skip: self.skip,
            limit: self.limit,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AgentGuardPageOptions> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AgentGuardPageOptions::parse(value, mode)
    }
}
impl fmt::Debug for AgentGuardPageOptionsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentGuardPageOptionsBuilder([REDACTED])")
    }
}
impl fmt::Debug for AgentGuardPageOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentGuardPageOptions([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000179`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AgentGuardRule {
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "vulnerability_types")]
    pub vulnerability_types: Vec<String>,
    #[serde(rename = "default_state")]
    pub default_state: String,
    #[serde(rename = "description")]
    pub description: String,
    #[serde(rename = "remediation")]
    pub remediation: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AgentGuardRule {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "uuid",
            "name",
            "vulnerability_types",
            "default_state",
            "description",
            "remediation",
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
        map.serialize_entry("vulnerability_types", &self.vulnerability_types)?;
        map.serialize_entry("default_state", &self.default_state)?;
        map.serialize_entry("description", &self.description)?;
        map.serialize_entry("remediation", &self.remediation)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AgentGuardRule {
    pub fn builder() -> AgentGuardRuleBuilder {
        AgentGuardRuleBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000179";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AgentGuardRuleBuilder {
    uuid: Option<String>,
    name: Option<String>,
    vulnerability_types: Option<Vec<String>>,
    default_state: Option<String>,
    description: Option<String>,
    remediation: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl AgentGuardRuleBuilder {
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn vulnerability_types(mut self, value: Vec<String>) -> Self {
        self.vulnerability_types = Some(value);
        self
    }
    pub fn default_state(mut self, value: String) -> Self {
        self.default_state = Some(value);
        self
    }
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    pub fn remediation(mut self, value: String) -> Self {
        self.remediation = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AgentGuardRule> {
        Ok(AgentGuardRule {
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            vulnerability_types: self
                .vulnerability_types
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            default_state: self
                .default_state
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            remediation: self
                .remediation
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<AgentGuardRule> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AgentGuardRule::parse(value, mode)
    }
}
impl fmt::Debug for AgentGuardRuleBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentGuardRuleBuilder([REDACTED])")
    }
}
impl fmt::Debug for AgentGuardRule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentGuardRule([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000188`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AgentGuardRuleList {
    #[serde(rename = "pagination")]
    pub pagination: AgentGuardRuleListPagination,
    #[serde(rename = "rules")]
    pub rules: Vec<AgentGuardRule>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AgentGuardRuleList {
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
impl AgentGuardRuleList {
    pub fn builder() -> AgentGuardRuleListBuilder {
        AgentGuardRuleListBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000188";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AgentGuardRuleListBuilder {
    pagination: Option<AgentGuardRuleListPagination>,
    rules: Option<Vec<AgentGuardRule>>,
    extensions: Extensions<JsonValue>,
}
impl AgentGuardRuleListBuilder {
    pub fn pagination(mut self, value: AgentGuardRuleListPagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn rules(mut self, value: Vec<AgentGuardRule>) -> Self {
        self.rules = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AgentGuardRuleList> {
        Ok(AgentGuardRuleList {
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
    ) -> crate::Result<AgentGuardRuleList> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AgentGuardRuleList::parse(value, mode)
    }
}
impl fmt::Debug for AgentGuardRuleListBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentGuardRuleListBuilder([REDACTED])")
    }
}
impl fmt::Debug for AgentGuardRuleList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentGuardRuleList([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000102`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AgentGuardRuleListPagination {
    #[serde(rename = "total_items")]
    pub total_items: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AgentGuardRuleListPagination {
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
        map.serialize_entry("total_items", &self.total_items)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AgentGuardRuleListPagination {
    pub fn builder() -> AgentGuardRuleListPaginationBuilder {
        AgentGuardRuleListPaginationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000102";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AgentGuardRuleListPaginationBuilder {
    total_items: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl AgentGuardRuleListPaginationBuilder {
    pub fn total_items(mut self, value: FiniteNumber) -> Self {
        self.total_items = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AgentGuardRuleListPagination> {
        Ok(AgentGuardRuleListPagination {
            total_items: self
                .total_items
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AgentGuardRuleListPagination> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AgentGuardRuleListPagination::parse(value, mode)
    }
}
impl fmt::Debug for AgentGuardRuleListPaginationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentGuardRuleListPaginationBuilder([REDACTED])")
    }
}
impl fmt::Debug for AgentGuardRuleListPagination {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentGuardRuleListPagination([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000106`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AgentGuardScan {
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(rename = "tsg_id")]
    pub tsg_id: String,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "updated_at")]
    pub updated_at: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "git_url")]
    pub git_url: Nullable<String>,
    #[serde(rename = "artifact_type")]
    pub artifact_type: Nullable<String>,
    #[serde(rename = "status")]
    pub status: String,
    #[serde(rename = "error_message")]
    pub error_message: Nullable<String>,
    #[serde(rename = "summary")]
    pub summary: Nullable<AgentGuardScanSummary>,
    #[serde(rename = "eval_outcome")]
    pub eval_outcome: Nullable<String>,
    #[serde(rename = "eval_summary")]
    pub eval_summary: Nullable<AgentGuardScanEvalSummary>,
    #[serde(rename = "eval_details")]
    pub eval_details: Nullable<AgentGuardScanEvalDetails>,
    #[serde(rename = "duration_seconds")]
    pub duration_seconds: Nullable<FiniteNumber>,
    #[serde(rename = "fingerprint")]
    pub fingerprint: Nullable<String>,
    #[serde(rename = "scanner_version")]
    pub scanner_version: Nullable<String>,
    #[serde(rename = "device_metadata")]
    pub device_metadata: Nullable<TypedMap<JsonValue>>,
    #[serde(rename = "parent_uuid")]
    pub parent_uuid: Nullable<String>,
    #[serde(rename = "is_batch")]
    pub is_batch: bool,
    #[serde(rename = "child_scan_uuids")]
    pub child_scan_uuids: Vec<String>,
    #[serde(rename = "batch_summary", default)]
    pub batch_summary: Patch<JsonValue>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AgentGuardScan {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "uuid",
            "tsg_id",
            "created_at",
            "updated_at",
            "name",
            "git_url",
            "artifact_type",
            "status",
            "error_message",
            "summary",
            "eval_outcome",
            "eval_summary",
            "eval_details",
            "duration_seconds",
            "fingerprint",
            "scanner_version",
            "device_metadata",
            "parent_uuid",
            "is_batch",
            "child_scan_uuids",
            "batch_summary",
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
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("updated_at", &self.updated_at)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("git_url", &self.git_url)?;
        map.serialize_entry("artifact_type", &self.artifact_type)?;
        map.serialize_entry("status", &self.status)?;
        map.serialize_entry("error_message", &self.error_message)?;
        map.serialize_entry("summary", &self.summary)?;
        map.serialize_entry("eval_outcome", &self.eval_outcome)?;
        map.serialize_entry("eval_summary", &self.eval_summary)?;
        map.serialize_entry("eval_details", &self.eval_details)?;
        map.serialize_entry("duration_seconds", &self.duration_seconds)?;
        map.serialize_entry("fingerprint", &self.fingerprint)?;
        map.serialize_entry("scanner_version", &self.scanner_version)?;
        map.serialize_entry("device_metadata", &self.device_metadata)?;
        map.serialize_entry("parent_uuid", &self.parent_uuid)?;
        map.serialize_entry("is_batch", &self.is_batch)?;
        map.serialize_entry("child_scan_uuids", &self.child_scan_uuids)?;
        if !self.batch_summary.is_unset() {
            map.serialize_entry("batch_summary", &self.batch_summary)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AgentGuardScan {
    pub fn builder() -> AgentGuardScanBuilder {
        AgentGuardScanBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_adopt2612_s000106";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AgentGuardScanBuilder {
    uuid: Option<String>,
    tsg_id: Option<String>,
    created_at: Option<String>,
    updated_at: Option<String>,
    name: Option<String>,
    git_url: Option<Nullable<String>>,
    artifact_type: Option<Nullable<String>>,
    status: Option<String>,
    error_message: Option<Nullable<String>>,
    summary: Option<Nullable<AgentGuardScanSummary>>,
    eval_outcome: Option<Nullable<String>>,
    eval_summary: Option<Nullable<AgentGuardScanEvalSummary>>,
    eval_details: Option<Nullable<AgentGuardScanEvalDetails>>,
    duration_seconds: Option<Nullable<FiniteNumber>>,
    fingerprint: Option<Nullable<String>>,
    scanner_version: Option<Nullable<String>>,
    device_metadata: Option<Nullable<TypedMap<JsonValue>>>,
    parent_uuid: Option<Nullable<String>>,
    is_batch: Option<bool>,
    child_scan_uuids: Option<Vec<String>>,
    batch_summary: Patch<JsonValue>,
    extensions: Extensions<JsonValue>,
}
impl AgentGuardScanBuilder {
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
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
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn git_url(mut self, value: Nullable<String>) -> Self {
        self.git_url = Some(value);
        self
    }
    pub fn artifact_type(mut self, value: Nullable<String>) -> Self {
        self.artifact_type = Some(value);
        self
    }
    pub fn status(mut self, value: String) -> Self {
        self.status = Some(value);
        self
    }
    pub fn error_message(mut self, value: Nullable<String>) -> Self {
        self.error_message = Some(value);
        self
    }
    pub fn summary(mut self, value: Nullable<AgentGuardScanSummary>) -> Self {
        self.summary = Some(value);
        self
    }
    pub fn eval_outcome(mut self, value: Nullable<String>) -> Self {
        self.eval_outcome = Some(value);
        self
    }
    pub fn eval_summary(mut self, value: Nullable<AgentGuardScanEvalSummary>) -> Self {
        self.eval_summary = Some(value);
        self
    }
    pub fn eval_details(mut self, value: Nullable<AgentGuardScanEvalDetails>) -> Self {
        self.eval_details = Some(value);
        self
    }
    pub fn duration_seconds(mut self, value: Nullable<FiniteNumber>) -> Self {
        self.duration_seconds = Some(value);
        self
    }
    pub fn fingerprint(mut self, value: Nullable<String>) -> Self {
        self.fingerprint = Some(value);
        self
    }
    pub fn scanner_version(mut self, value: Nullable<String>) -> Self {
        self.scanner_version = Some(value);
        self
    }
    pub fn device_metadata(mut self, value: Nullable<TypedMap<JsonValue>>) -> Self {
        self.device_metadata = Some(value);
        self
    }
    pub fn parent_uuid(mut self, value: Nullable<String>) -> Self {
        self.parent_uuid = Some(value);
        self
    }
    pub fn is_batch(mut self, value: bool) -> Self {
        self.is_batch = Some(value);
        self
    }
    pub fn child_scan_uuids(mut self, value: Vec<String>) -> Self {
        self.child_scan_uuids = Some(value);
        self
    }
    pub fn batch_summary(mut self, value: Patch<JsonValue>) -> Self {
        self.batch_summary = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AgentGuardScan> {
        Ok(AgentGuardScan {
            uuid: self
                .uuid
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
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            git_url: self
                .git_url
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            artifact_type: self
                .artifact_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            error_message: self
                .error_message
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            summary: self
                .summary
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            eval_outcome: self
                .eval_outcome
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            eval_summary: self
                .eval_summary
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            eval_details: self
                .eval_details
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            duration_seconds: self
                .duration_seconds
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            fingerprint: self
                .fingerprint
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            scanner_version: self
                .scanner_version
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            device_metadata: self
                .device_metadata
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            parent_uuid: self
                .parent_uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            is_batch: self
                .is_batch
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            child_scan_uuids: self
                .child_scan_uuids
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            batch_summary: self.batch_summary,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<AgentGuardScan> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AgentGuardScan::parse(value, mode)
    }
}
impl fmt::Debug for AgentGuardScanBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentGuardScanBuilder([REDACTED])")
    }
}
impl fmt::Debug for AgentGuardScan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentGuardScan([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000122`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AgentGuardScanEvalDetails {
    #[serde(rename = "rule_outcomes")]
    pub rule_outcomes: Vec<AgentGuardScanEvalDetailsRuleOutcomesItem>,
    #[serde(rename = "skill_override_applied")]
    pub skill_override_applied: bool,
    #[serde(rename = "unknown_findings")]
    pub unknown_findings: Vec<JsonValue>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AgentGuardScanEvalDetails {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "rule_outcomes",
            "skill_override_applied",
            "unknown_findings",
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
        map.serialize_entry("rule_outcomes", &self.rule_outcomes)?;
        map.serialize_entry("skill_override_applied", &self.skill_override_applied)?;
        map.serialize_entry("unknown_findings", &self.unknown_findings)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AgentGuardScanEvalDetails {
    pub fn builder() -> AgentGuardScanEvalDetailsBuilder {
        AgentGuardScanEvalDetailsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000122";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AgentGuardScanEvalDetailsBuilder {
    rule_outcomes: Option<Vec<AgentGuardScanEvalDetailsRuleOutcomesItem>>,
    skill_override_applied: Option<bool>,
    unknown_findings: Option<Vec<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl AgentGuardScanEvalDetailsBuilder {
    pub fn rule_outcomes(mut self, value: Vec<AgentGuardScanEvalDetailsRuleOutcomesItem>) -> Self {
        self.rule_outcomes = Some(value);
        self
    }
    pub fn skill_override_applied(mut self, value: bool) -> Self {
        self.skill_override_applied = Some(value);
        self
    }
    pub fn unknown_findings(mut self, value: Vec<JsonValue>) -> Self {
        self.unknown_findings = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AgentGuardScanEvalDetails> {
        Ok(AgentGuardScanEvalDetails {
            rule_outcomes: self
                .rule_outcomes
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            skill_override_applied: self
                .skill_override_applied
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            unknown_findings: self
                .unknown_findings
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AgentGuardScanEvalDetails> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AgentGuardScanEvalDetails::parse(value, mode)
    }
}
impl fmt::Debug for AgentGuardScanEvalDetailsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentGuardScanEvalDetailsBuilder([REDACTED])")
    }
}
impl fmt::Debug for AgentGuardScanEvalDetails {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentGuardScanEvalDetails([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000125`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AgentGuardScanEvalDetailsRuleOutcomesItem {
    #[serde(rename = "rule_instance_uuid")]
    pub rule_instance_uuid: String,
    #[serde(rename = "rule_name")]
    pub rule_name: String,
    #[serde(rename = "vulnerability_types")]
    pub vulnerability_types: Vec<String>,
    #[serde(rename = "state")]
    pub state: String,
    #[serde(rename = "outcome")]
    pub outcome: String,
    #[serde(rename = "description")]
    pub description: String,
    #[serde(rename = "remediation")]
    pub remediation: String,
    #[serde(rename = "vulnerability_count")]
    pub vulnerability_count: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AgentGuardScanEvalDetailsRuleOutcomesItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "rule_instance_uuid",
            "rule_name",
            "vulnerability_types",
            "state",
            "outcome",
            "description",
            "remediation",
            "vulnerability_count",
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
        map.serialize_entry("rule_instance_uuid", &self.rule_instance_uuid)?;
        map.serialize_entry("rule_name", &self.rule_name)?;
        map.serialize_entry("vulnerability_types", &self.vulnerability_types)?;
        map.serialize_entry("state", &self.state)?;
        map.serialize_entry("outcome", &self.outcome)?;
        map.serialize_entry("description", &self.description)?;
        map.serialize_entry("remediation", &self.remediation)?;
        map.serialize_entry("vulnerability_count", &self.vulnerability_count)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AgentGuardScanEvalDetailsRuleOutcomesItem {
    pub fn builder() -> AgentGuardScanEvalDetailsRuleOutcomesItemBuilder {
        AgentGuardScanEvalDetailsRuleOutcomesItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000125";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AgentGuardScanEvalDetailsRuleOutcomesItemBuilder {
    rule_instance_uuid: Option<String>,
    rule_name: Option<String>,
    vulnerability_types: Option<Vec<String>>,
    state: Option<String>,
    outcome: Option<String>,
    description: Option<String>,
    remediation: Option<String>,
    vulnerability_count: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl AgentGuardScanEvalDetailsRuleOutcomesItemBuilder {
    pub fn rule_instance_uuid(mut self, value: String) -> Self {
        self.rule_instance_uuid = Some(value);
        self
    }
    pub fn rule_name(mut self, value: String) -> Self {
        self.rule_name = Some(value);
        self
    }
    pub fn vulnerability_types(mut self, value: Vec<String>) -> Self {
        self.vulnerability_types = Some(value);
        self
    }
    pub fn state(mut self, value: String) -> Self {
        self.state = Some(value);
        self
    }
    pub fn outcome(mut self, value: String) -> Self {
        self.outcome = Some(value);
        self
    }
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    pub fn remediation(mut self, value: String) -> Self {
        self.remediation = Some(value);
        self
    }
    pub fn vulnerability_count(mut self, value: FiniteNumber) -> Self {
        self.vulnerability_count = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AgentGuardScanEvalDetailsRuleOutcomesItem> {
        Ok(AgentGuardScanEvalDetailsRuleOutcomesItem {
            rule_instance_uuid: self
                .rule_instance_uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rule_name: self
                .rule_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            vulnerability_types: self
                .vulnerability_types
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            state: self
                .state
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            outcome: self
                .outcome
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            remediation: self
                .remediation
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            vulnerability_count: self
                .vulnerability_count
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AgentGuardScanEvalDetailsRuleOutcomesItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AgentGuardScanEvalDetailsRuleOutcomesItem::parse(value, mode)
    }
}
impl fmt::Debug for AgentGuardScanEvalDetailsRuleOutcomesItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentGuardScanEvalDetailsRuleOutcomesItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for AgentGuardScanEvalDetailsRuleOutcomesItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentGuardScanEvalDetailsRuleOutcomesItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000119`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AgentGuardScanEvalSummary {
    #[serde(rename = "total_rules")]
    pub total_rules: FiniteNumber,
    #[serde(rename = "blocked")]
    pub blocked: FiniteNumber,
    #[serde(rename = "allowed")]
    pub allowed: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AgentGuardScanEvalSummary {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["total_rules", "blocked", "allowed"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("total_rules", &self.total_rules)?;
        map.serialize_entry("blocked", &self.blocked)?;
        map.serialize_entry("allowed", &self.allowed)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AgentGuardScanEvalSummary {
    pub fn builder() -> AgentGuardScanEvalSummaryBuilder {
        AgentGuardScanEvalSummaryBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000119";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AgentGuardScanEvalSummaryBuilder {
    total_rules: Option<FiniteNumber>,
    blocked: Option<FiniteNumber>,
    allowed: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl AgentGuardScanEvalSummaryBuilder {
    pub fn total_rules(mut self, value: FiniteNumber) -> Self {
        self.total_rules = Some(value);
        self
    }
    pub fn blocked(mut self, value: FiniteNumber) -> Self {
        self.blocked = Some(value);
        self
    }
    pub fn allowed(mut self, value: FiniteNumber) -> Self {
        self.allowed = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AgentGuardScanEvalSummary> {
        Ok(AgentGuardScanEvalSummary {
            total_rules: self
                .total_rules
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            blocked: self
                .blocked
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            allowed: self
                .allowed
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AgentGuardScanEvalSummary> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AgentGuardScanEvalSummary::parse(value, mode)
    }
}
impl fmt::Debug for AgentGuardScanEvalSummaryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentGuardScanEvalSummaryBuilder([REDACTED])")
    }
}
impl fmt::Debug for AgentGuardScanEvalSummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentGuardScanEvalSummary([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000149`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AgentGuardScanList {
    #[serde(rename = "pagination")]
    pub pagination: AgentGuardRuleListPagination,
    #[serde(rename = "scans")]
    pub scans: Vec<AgentGuardScan>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AgentGuardScanList {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["pagination", "scans"];
        if self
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
        map.serialize_entry("scans", &self.scans)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AgentGuardScanList {
    pub fn builder() -> AgentGuardScanListBuilder {
        AgentGuardScanListBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_adopt2612_s000149";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AgentGuardScanListBuilder {
    pagination: Option<AgentGuardRuleListPagination>,
    scans: Option<Vec<AgentGuardScan>>,
    extensions: Extensions<JsonValue>,
}
impl AgentGuardScanListBuilder {
    pub fn pagination(mut self, value: AgentGuardRuleListPagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn scans(mut self, value: Vec<AgentGuardScan>) -> Self {
        self.scans = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AgentGuardScanList> {
        Ok(AgentGuardScanList {
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            scans: self
                .scans
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AgentGuardScanList> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AgentGuardScanList::parse(value, mode)
    }
}
impl fmt::Debug for AgentGuardScanListBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentGuardScanListBuilder([REDACTED])")
    }
}
impl fmt::Debug for AgentGuardScanList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentGuardScanList([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000196`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AgentGuardScanListOptions {
    #[serde(rename = "skip", default)]
    pub skip: Optional<FiniteNumber>,
    #[serde(rename = "limit", default)]
    pub limit: Optional<FiniteNumber>,
    #[serde(rename = "isBackgroundRefresh", default)]
    pub is_background_refresh: Optional<bool>,
    #[serde(rename = "start_time", default)]
    pub start_time: Optional<String>,
    #[serde(rename = "end_time", default)]
    pub end_time: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AgentGuardScanListOptions {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "skip",
            "limit",
            "isBackgroundRefresh",
            "start_time",
            "end_time",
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
        if !self.skip.is_unset() {
            map.serialize_entry("skip", &self.skip)?;
        }
        if !self.limit.is_unset() {
            map.serialize_entry("limit", &self.limit)?;
        }
        if !self.is_background_refresh.is_unset() {
            map.serialize_entry("isBackgroundRefresh", &self.is_background_refresh)?;
        }
        if !self.start_time.is_unset() {
            map.serialize_entry("start_time", &self.start_time)?;
        }
        if !self.end_time.is_unset() {
            map.serialize_entry("end_time", &self.end_time)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AgentGuardScanListOptions {
    pub fn builder() -> AgentGuardScanListOptionsBuilder {
        AgentGuardScanListOptionsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000196";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AgentGuardScanListOptionsBuilder {
    skip: Optional<FiniteNumber>,
    limit: Optional<FiniteNumber>,
    is_background_refresh: Optional<bool>,
    start_time: Optional<String>,
    end_time: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl AgentGuardScanListOptionsBuilder {
    pub fn skip(mut self, value: Optional<FiniteNumber>) -> Self {
        self.skip = value;
        self
    }
    pub fn limit(mut self, value: Optional<FiniteNumber>) -> Self {
        self.limit = value;
        self
    }
    pub fn is_background_refresh(mut self, value: Optional<bool>) -> Self {
        self.is_background_refresh = value;
        self
    }
    pub fn start_time(mut self, value: Optional<String>) -> Self {
        self.start_time = value;
        self
    }
    pub fn end_time(mut self, value: Optional<String>) -> Self {
        self.end_time = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AgentGuardScanListOptions> {
        Ok(AgentGuardScanListOptions {
            skip: self.skip,
            limit: self.limit,
            is_background_refresh: self.is_background_refresh,
            start_time: self.start_time,
            end_time: self.end_time,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AgentGuardScanListOptions> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AgentGuardScanListOptions::parse(value, mode)
    }
}
impl fmt::Debug for AgentGuardScanListOptionsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentGuardScanListOptionsBuilder([REDACTED])")
    }
}
impl fmt::Debug for AgentGuardScanListOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentGuardScanListOptions([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000156`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AgentGuardScanStats {
    #[serde(rename = "unique_skills_scanned")]
    pub unique_skills_scanned: AgentGuardScanStatsUniqueSkillsScanned,
    #[serde(rename = "total_vulnerabilities_found")]
    pub total_vulnerabilities_found: AgentGuardScanStatsUniqueSkillsScanned,
    #[serde(rename = "top_vulnerability")]
    pub top_vulnerability: Nullable<AgentGuardScanStatsTopVulnerability>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AgentGuardScanStats {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "unique_skills_scanned",
            "total_vulnerabilities_found",
            "top_vulnerability",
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
        map.serialize_entry("unique_skills_scanned", &self.unique_skills_scanned)?;
        map.serialize_entry(
            "total_vulnerabilities_found",
            &self.total_vulnerabilities_found,
        )?;
        map.serialize_entry("top_vulnerability", &self.top_vulnerability)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AgentGuardScanStats {
    pub fn builder() -> AgentGuardScanStatsBuilder {
        AgentGuardScanStatsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000156";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AgentGuardScanStatsBuilder {
    unique_skills_scanned: Option<AgentGuardScanStatsUniqueSkillsScanned>,
    total_vulnerabilities_found: Option<AgentGuardScanStatsUniqueSkillsScanned>,
    top_vulnerability: Option<Nullable<AgentGuardScanStatsTopVulnerability>>,
    extensions: Extensions<JsonValue>,
}
impl AgentGuardScanStatsBuilder {
    pub fn unique_skills_scanned(mut self, value: AgentGuardScanStatsUniqueSkillsScanned) -> Self {
        self.unique_skills_scanned = Some(value);
        self
    }
    pub fn total_vulnerabilities_found(
        mut self,
        value: AgentGuardScanStatsUniqueSkillsScanned,
    ) -> Self {
        self.total_vulnerabilities_found = Some(value);
        self
    }
    pub fn top_vulnerability(
        mut self,
        value: Nullable<AgentGuardScanStatsTopVulnerability>,
    ) -> Self {
        self.top_vulnerability = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AgentGuardScanStats> {
        Ok(AgentGuardScanStats {
            unique_skills_scanned: self
                .unique_skills_scanned
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total_vulnerabilities_found: self
                .total_vulnerabilities_found
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            top_vulnerability: self
                .top_vulnerability
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AgentGuardScanStats> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AgentGuardScanStats::parse(value, mode)
    }
}
impl fmt::Debug for AgentGuardScanStatsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentGuardScanStatsBuilder([REDACTED])")
    }
}
impl fmt::Debug for AgentGuardScanStats {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentGuardScanStats([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000159`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AgentGuardScanStatsTopVulnerability {
    #[serde(rename = "vulnerability_type")]
    pub vulnerability_type: String,
    #[serde(rename = "finding_count")]
    pub finding_count: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AgentGuardScanStatsTopVulnerability {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["vulnerability_type", "finding_count"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("vulnerability_type", &self.vulnerability_type)?;
        map.serialize_entry("finding_count", &self.finding_count)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AgentGuardScanStatsTopVulnerability {
    pub fn builder() -> AgentGuardScanStatsTopVulnerabilityBuilder {
        AgentGuardScanStatsTopVulnerabilityBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000159";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AgentGuardScanStatsTopVulnerabilityBuilder {
    vulnerability_type: Option<String>,
    finding_count: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl AgentGuardScanStatsTopVulnerabilityBuilder {
    pub fn vulnerability_type(mut self, value: String) -> Self {
        self.vulnerability_type = Some(value);
        self
    }
    pub fn finding_count(mut self, value: FiniteNumber) -> Self {
        self.finding_count = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AgentGuardScanStatsTopVulnerability> {
        Ok(AgentGuardScanStatsTopVulnerability {
            vulnerability_type: self
                .vulnerability_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            finding_count: self
                .finding_count
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AgentGuardScanStatsTopVulnerability> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AgentGuardScanStatsTopVulnerability::parse(value, mode)
    }
}
impl fmt::Debug for AgentGuardScanStatsTopVulnerabilityBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentGuardScanStatsTopVulnerabilityBuilder([REDACTED])")
    }
}
impl fmt::Debug for AgentGuardScanStatsTopVulnerability {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentGuardScanStatsTopVulnerability([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000152`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AgentGuardScanStatsUniqueSkillsScanned {
    #[serde(rename = "count")]
    pub count: FiniteNumber,
    #[serde(rename = "percent_change")]
    pub percent_change: Nullable<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AgentGuardScanStatsUniqueSkillsScanned {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["count", "percent_change"];
        if self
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
        map.serialize_entry("percent_change", &self.percent_change)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AgentGuardScanStatsUniqueSkillsScanned {
    pub fn builder() -> AgentGuardScanStatsUniqueSkillsScannedBuilder {
        AgentGuardScanStatsUniqueSkillsScannedBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000152";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AgentGuardScanStatsUniqueSkillsScannedBuilder {
    count: Option<FiniteNumber>,
    percent_change: Option<Nullable<FiniteNumber>>,
    extensions: Extensions<JsonValue>,
}
impl AgentGuardScanStatsUniqueSkillsScannedBuilder {
    pub fn count(mut self, value: FiniteNumber) -> Self {
        self.count = Some(value);
        self
    }
    pub fn percent_change(mut self, value: Nullable<FiniteNumber>) -> Self {
        self.percent_change = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AgentGuardScanStatsUniqueSkillsScanned> {
        Ok(AgentGuardScanStatsUniqueSkillsScanned {
            count: self
                .count
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            percent_change: self
                .percent_change
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AgentGuardScanStatsUniqueSkillsScanned> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AgentGuardScanStatsUniqueSkillsScanned::parse(value, mode)
    }
}
impl fmt::Debug for AgentGuardScanStatsUniqueSkillsScannedBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentGuardScanStatsUniqueSkillsScannedBuilder([REDACTED])")
    }
}
impl fmt::Debug for AgentGuardScanStatsUniqueSkillsScanned {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentGuardScanStatsUniqueSkillsScanned([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000116`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AgentGuardScanSummary {
    #[serde(rename = "vulnerability_count")]
    pub vulnerability_count: FiniteNumber,
    #[serde(rename = "attack_chain_count")]
    pub attack_chain_count: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AgentGuardScanSummary {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["vulnerability_count", "attack_chain_count"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("vulnerability_count", &self.vulnerability_count)?;
        map.serialize_entry("attack_chain_count", &self.attack_chain_count)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AgentGuardScanSummary {
    pub fn builder() -> AgentGuardScanSummaryBuilder {
        AgentGuardScanSummaryBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000116";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AgentGuardScanSummaryBuilder {
    vulnerability_count: Option<FiniteNumber>,
    attack_chain_count: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl AgentGuardScanSummaryBuilder {
    pub fn vulnerability_count(mut self, value: FiniteNumber) -> Self {
        self.vulnerability_count = Some(value);
        self
    }
    pub fn attack_chain_count(mut self, value: FiniteNumber) -> Self {
        self.attack_chain_count = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AgentGuardScanSummary> {
        Ok(AgentGuardScanSummary {
            vulnerability_count: self
                .vulnerability_count
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            attack_chain_count: self
                .attack_chain_count
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AgentGuardScanSummary> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AgentGuardScanSummary::parse(value, mode)
    }
}
impl fmt::Debug for AgentGuardScanSummaryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentGuardScanSummaryBuilder([REDACTED])")
    }
}
impl fmt::Debug for AgentGuardScanSummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentGuardScanSummary([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000204`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AgentGuardStatsOptions {
    #[serde(rename = "time_period", default)]
    pub time_period: Optional<AgentGuardStatsOptionsTimePeriod>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AgentGuardStatsOptions {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["time_period"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.time_period.is_unset() {
            map.serialize_entry("time_period", &self.time_period)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AgentGuardStatsOptions {
    pub fn builder() -> AgentGuardStatsOptionsBuilder {
        AgentGuardStatsOptionsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000204";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AgentGuardStatsOptionsBuilder {
    time_period: Optional<AgentGuardStatsOptionsTimePeriod>,
    extensions: Extensions<JsonValue>,
}
impl AgentGuardStatsOptionsBuilder {
    pub fn time_period(mut self, value: Optional<AgentGuardStatsOptionsTimePeriod>) -> Self {
        self.time_period = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AgentGuardStatsOptions> {
        Ok(AgentGuardStatsOptions {
            time_period: self.time_period,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AgentGuardStatsOptions> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AgentGuardStatsOptions::parse(value, mode)
    }
}
impl fmt::Debug for AgentGuardStatsOptionsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentGuardStatsOptionsBuilder([REDACTED])")
    }
}
impl fmt::Debug for AgentGuardStatsOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentGuardStatsOptions([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000207`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AgentGuardStatsOptionsTimePeriod {
    Model30DAYS,
}
impl AgentGuardStatsOptionsTimePeriod {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Model30DAYS => "30_DAYS",
        }
    }
}
impl Serialize for AgentGuardStatsOptionsTimePeriod {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for AgentGuardStatsOptionsTimePeriod {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "30_DAYS" => Ok(Self::Model30DAYS),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for AgentGuardStatsOptionsTimePeriod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentGuardStatsOptionsTimePeriod([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000162`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AgentGuardVulnerability {
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(rename = "tsg_id")]
    pub tsg_id: String,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "updated_at")]
    pub updated_at: String,
    #[serde(rename = "scan_uuid")]
    pub scan_uuid: String,
    #[serde(rename = "title")]
    pub title: String,
    #[serde(rename = "description")]
    pub description: String,
    #[serde(rename = "vulnerability_type")]
    pub vulnerability_type: String,
    #[serde(rename = "file_path")]
    pub file_path: String,
    #[serde(rename = "node_id")]
    pub node_id: Nullable<String>,
    #[serde(rename = "node_type")]
    pub node_type: Nullable<String>,
    #[serde(rename = "node_name")]
    pub node_name: Nullable<String>,
    #[serde(rename = "remediation_description")]
    pub remediation_description: Nullable<String>,
    #[serde(rename = "original_code")]
    pub original_code: Nullable<String>,
    #[serde(rename = "suggested_code")]
    pub suggested_code: Nullable<String>,
    #[serde(rename = "attack_chain_count")]
    pub attack_chain_count: FiniteNumber,
    #[serde(rename = "attack_chain_uuids")]
    pub attack_chain_uuids: Vec<String>,
    #[serde(rename = "type_description")]
    pub type_description: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AgentGuardVulnerability {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "uuid",
            "tsg_id",
            "created_at",
            "updated_at",
            "scan_uuid",
            "title",
            "description",
            "vulnerability_type",
            "file_path",
            "node_id",
            "node_type",
            "node_name",
            "remediation_description",
            "original_code",
            "suggested_code",
            "attack_chain_count",
            "attack_chain_uuids",
            "type_description",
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
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("updated_at", &self.updated_at)?;
        map.serialize_entry("scan_uuid", &self.scan_uuid)?;
        map.serialize_entry("title", &self.title)?;
        map.serialize_entry("description", &self.description)?;
        map.serialize_entry("vulnerability_type", &self.vulnerability_type)?;
        map.serialize_entry("file_path", &self.file_path)?;
        map.serialize_entry("node_id", &self.node_id)?;
        map.serialize_entry("node_type", &self.node_type)?;
        map.serialize_entry("node_name", &self.node_name)?;
        map.serialize_entry("remediation_description", &self.remediation_description)?;
        map.serialize_entry("original_code", &self.original_code)?;
        map.serialize_entry("suggested_code", &self.suggested_code)?;
        map.serialize_entry("attack_chain_count", &self.attack_chain_count)?;
        map.serialize_entry("attack_chain_uuids", &self.attack_chain_uuids)?;
        map.serialize_entry("type_description", &self.type_description)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AgentGuardVulnerability {
    pub fn builder() -> AgentGuardVulnerabilityBuilder {
        AgentGuardVulnerabilityBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000162";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AgentGuardVulnerabilityBuilder {
    uuid: Option<String>,
    tsg_id: Option<String>,
    created_at: Option<String>,
    updated_at: Option<String>,
    scan_uuid: Option<String>,
    title: Option<String>,
    description: Option<String>,
    vulnerability_type: Option<String>,
    file_path: Option<String>,
    node_id: Option<Nullable<String>>,
    node_type: Option<Nullable<String>>,
    node_name: Option<Nullable<String>>,
    remediation_description: Option<Nullable<String>>,
    original_code: Option<Nullable<String>>,
    suggested_code: Option<Nullable<String>>,
    attack_chain_count: Option<FiniteNumber>,
    attack_chain_uuids: Option<Vec<String>>,
    type_description: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl AgentGuardVulnerabilityBuilder {
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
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
    pub fn scan_uuid(mut self, value: String) -> Self {
        self.scan_uuid = Some(value);
        self
    }
    pub fn title(mut self, value: String) -> Self {
        self.title = Some(value);
        self
    }
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    pub fn vulnerability_type(mut self, value: String) -> Self {
        self.vulnerability_type = Some(value);
        self
    }
    pub fn file_path(mut self, value: String) -> Self {
        self.file_path = Some(value);
        self
    }
    pub fn node_id(mut self, value: Nullable<String>) -> Self {
        self.node_id = Some(value);
        self
    }
    pub fn node_type(mut self, value: Nullable<String>) -> Self {
        self.node_type = Some(value);
        self
    }
    pub fn node_name(mut self, value: Nullable<String>) -> Self {
        self.node_name = Some(value);
        self
    }
    pub fn remediation_description(mut self, value: Nullable<String>) -> Self {
        self.remediation_description = Some(value);
        self
    }
    pub fn original_code(mut self, value: Nullable<String>) -> Self {
        self.original_code = Some(value);
        self
    }
    pub fn suggested_code(mut self, value: Nullable<String>) -> Self {
        self.suggested_code = Some(value);
        self
    }
    pub fn attack_chain_count(mut self, value: FiniteNumber) -> Self {
        self.attack_chain_count = Some(value);
        self
    }
    pub fn attack_chain_uuids(mut self, value: Vec<String>) -> Self {
        self.attack_chain_uuids = Some(value);
        self
    }
    pub fn type_description(mut self, value: String) -> Self {
        self.type_description = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AgentGuardVulnerability> {
        Ok(AgentGuardVulnerability {
            uuid: self
                .uuid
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
            scan_uuid: self
                .scan_uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            title: self
                .title
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            vulnerability_type: self
                .vulnerability_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            file_path: self
                .file_path
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            node_id: self
                .node_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            node_type: self
                .node_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            node_name: self
                .node_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            remediation_description: self
                .remediation_description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            original_code: self
                .original_code
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            suggested_code: self
                .suggested_code
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            attack_chain_count: self
                .attack_chain_count
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            attack_chain_uuids: self
                .attack_chain_uuids
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            type_description: self
                .type_description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AgentGuardVulnerability> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AgentGuardVulnerability::parse(value, mode)
    }
}
impl fmt::Debug for AgentGuardVulnerabilityBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentGuardVulnerabilityBuilder([REDACTED])")
    }
}
impl fmt::Debug for AgentGuardVulnerability {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentGuardVulnerability([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000176`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AgentGuardVulnerabilityList {
    #[serde(rename = "pagination")]
    pub pagination: AgentGuardRuleListPagination,
    #[serde(rename = "vulnerabilities")]
    pub vulnerabilities: Vec<AgentGuardVulnerability>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AgentGuardVulnerabilityList {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["pagination", "vulnerabilities"];
        if self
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
        map.serialize_entry("vulnerabilities", &self.vulnerabilities)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AgentGuardVulnerabilityList {
    pub fn builder() -> AgentGuardVulnerabilityListBuilder {
        AgentGuardVulnerabilityListBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000176";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AgentGuardVulnerabilityListBuilder {
    pagination: Option<AgentGuardRuleListPagination>,
    vulnerabilities: Option<Vec<AgentGuardVulnerability>>,
    extensions: Extensions<JsonValue>,
}
impl AgentGuardVulnerabilityListBuilder {
    pub fn pagination(mut self, value: AgentGuardRuleListPagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn vulnerabilities(mut self, value: Vec<AgentGuardVulnerability>) -> Self {
        self.vulnerabilities = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AgentGuardVulnerabilityList> {
        Ok(AgentGuardVulnerabilityList {
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            vulnerabilities: self
                .vulnerabilities
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AgentGuardVulnerabilityList> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AgentGuardVulnerabilityList::parse(value, mode)
    }
}
impl fmt::Debug for AgentGuardVulnerabilityListBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentGuardVulnerabilityListBuilder([REDACTED])")
    }
}
impl fmt::Debug for AgentGuardVulnerabilityList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentGuardVulnerabilityList([REDACTED])")
    }
}
