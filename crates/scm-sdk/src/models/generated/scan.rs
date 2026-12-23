//! Generated native models. Regenerate with tools/generate_models.py.
#![allow(clippy::large_enum_variant)]
#![allow(unused_imports)]
use super::support::*;
use super::*;
use crate::data::{FiniteNumber, JsonObject, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract for frozen schema `s007857`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AgentEntry {
    #[serde(rename = "category_type", default)]
    pub category_type: Optional<String>,
    #[serde(rename = "verdict", default)]
    pub verdict: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AgentEntry {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["category_type", "verdict"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.category_type.is_unset() {
            map.serialize_entry("category_type", &self.category_type)?;
        }
        if !self.verdict.is_unset() {
            map.serialize_entry("verdict", &self.verdict)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AgentEntry {
    pub fn builder() -> AgentEntryBuilder {
        AgentEntryBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007857";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AgentEntryBuilder {
    category_type: Optional<String>,
    verdict: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl AgentEntryBuilder {
    pub fn category_type(mut self, value: Optional<String>) -> Self {
        self.category_type = value;
        self
    }
    pub fn verdict(mut self, value: Optional<String>) -> Self {
        self.verdict = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AgentEntry> {
        Ok(AgentEntry {
            category_type: self.category_type,
            verdict: self.verdict,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<AgentEntry> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AgentEntry::parse(value, mode)
    }
}
impl fmt::Debug for AgentEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for AgentEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentEntry([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007863`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AgentReport {
    #[serde(rename = "model_verdict", default)]
    pub model_verdict: Optional<String>,
    #[serde(rename = "agent_framework", default)]
    pub agent_framework: Optional<String>,
    #[serde(rename = "agent_patterns", default)]
    pub agent_patterns: Optional<Vec<AgentEntry>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AgentReport {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["model_verdict", "agent_framework", "agent_patterns"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.model_verdict.is_unset() {
            map.serialize_entry("model_verdict", &self.model_verdict)?;
        }
        if !self.agent_framework.is_unset() {
            map.serialize_entry("agent_framework", &self.agent_framework)?;
        }
        if !self.agent_patterns.is_unset() {
            map.serialize_entry("agent_patterns", &self.agent_patterns)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AgentReport {
    pub fn builder() -> AgentReportBuilder {
        AgentReportBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007863";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AgentReportBuilder {
    model_verdict: Optional<String>,
    agent_framework: Optional<String>,
    agent_patterns: Optional<Vec<AgentEntry>>,
    extensions: Extensions<JsonValue>,
}
impl AgentReportBuilder {
    pub fn model_verdict(mut self, value: Optional<String>) -> Self {
        self.model_verdict = value;
        self
    }
    pub fn agent_framework(mut self, value: Optional<String>) -> Self {
        self.agent_framework = value;
        self
    }
    pub fn agent_patterns(mut self, value: Optional<Vec<AgentEntry>>) -> Self {
        self.agent_patterns = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AgentReport> {
        Ok(AgentReport {
            model_verdict: self.model_verdict,
            agent_framework: self.agent_framework,
            agent_patterns: self.agent_patterns,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<AgentReport> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AgentReport::parse(value, mode)
    }
}
impl fmt::Debug for AgentReportBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentReportBuilder([REDACTED])")
    }
}
impl fmt::Debug for AgentReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentReport([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007738`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AiProfile {
    #[serde(rename = "profile_id", default)]
    pub profile_id: Optional<String>,
    #[serde(rename = "profile_name", default)]
    pub profile_name: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AiProfile {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["profile_id", "profile_name"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.profile_id.is_unset() {
            map.serialize_entry("profile_id", &self.profile_id)?;
        }
        if !self.profile_name.is_unset() {
            map.serialize_entry("profile_name", &self.profile_name)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AiProfile {
    pub fn builder() -> AiProfileBuilder {
        AiProfileBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007738";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AiProfileBuilder {
    profile_id: Optional<String>,
    profile_name: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl AiProfileBuilder {
    pub fn profile_id(mut self, value: Optional<String>) -> Self {
        self.profile_id = value;
        self
    }
    pub fn profile_name(mut self, value: Optional<String>) -> Self {
        self.profile_name = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AiProfile> {
        Ok(AiProfile {
            profile_id: self.profile_id,
            profile_name: self.profile_name,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<AiProfile> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AiProfile::parse(value, mode)
    }
}
impl fmt::Debug for AiProfileBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AiProfileBuilder([REDACTED])")
    }
}
impl fmt::Debug for AiProfile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AiProfile([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007745`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AsyncScanObject {
    #[serde(rename = "req_id")]
    pub req_id: FiniteNumber,
    #[serde(rename = "scan_req")]
    pub scan_req: ScanRequest,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AsyncScanObject {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["req_id", "scan_req"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("req_id", &self.req_id)?;
        map.serialize_entry("scan_req", &self.scan_req)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AsyncScanObject {
    pub fn builder() -> AsyncScanObjectBuilder {
        AsyncScanObjectBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007745";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AsyncScanObjectBuilder {
    req_id: Option<FiniteNumber>,
    scan_req: Option<ScanRequest>,
    extensions: Extensions<JsonValue>,
}
impl AsyncScanObjectBuilder {
    pub fn req_id(mut self, value: FiniteNumber) -> Self {
        self.req_id = Some(value);
        self
    }
    pub fn scan_req(mut self, value: ScanRequest) -> Self {
        self.scan_req = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AsyncScanObject> {
        Ok(AsyncScanObject {
            req_id: self
                .req_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            scan_req: self
                .scan_req
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<AsyncScanObject> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AsyncScanObject::parse(value, mode)
    }
}
impl fmt::Debug for AsyncScanObjectBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AsyncScanObjectBuilder([REDACTED])")
    }
}
impl fmt::Debug for AsyncScanObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AsyncScanObject([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007803`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AsyncScanResponse {
    #[serde(rename = "received")]
    pub received: String,
    #[serde(rename = "scan_id")]
    pub scan_id: String,
    #[serde(rename = "report_id", default)]
    pub report_id: Optional<String>,
    #[serde(rename = "source", default)]
    pub source: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AsyncScanResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["received", "scan_id", "report_id", "source"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("received", &self.received)?;
        map.serialize_entry("scan_id", &self.scan_id)?;
        if !self.report_id.is_unset() {
            map.serialize_entry("report_id", &self.report_id)?;
        }
        if !self.source.is_unset() {
            map.serialize_entry("source", &self.source)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AsyncScanResponse {
    pub fn builder() -> AsyncScanResponseBuilder {
        AsyncScanResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007803";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AsyncScanResponseBuilder {
    received: Option<String>,
    scan_id: Option<String>,
    report_id: Optional<String>,
    source: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl AsyncScanResponseBuilder {
    pub fn received(mut self, value: String) -> Self {
        self.received = Some(value);
        self
    }
    pub fn scan_id(mut self, value: String) -> Self {
        self.scan_id = Some(value);
        self
    }
    pub fn report_id(mut self, value: Optional<String>) -> Self {
        self.report_id = value;
        self
    }
    pub fn source(mut self, value: Optional<String>) -> Self {
        self.source = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AsyncScanResponse> {
        Ok(AsyncScanResponse {
            received: self
                .received
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            scan_id: self
                .scan_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            report_id: self.report_id,
            source: self.source,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AsyncScanResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AsyncScanResponse::parse(value, mode)
    }
}
impl fmt::Debug for AsyncScanResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AsyncScanResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for AsyncScanResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AsyncScanResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007883`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CgReport {
    #[serde(rename = "status", default)]
    pub status: Optional<String>,
    #[serde(rename = "explanation", default)]
    pub explanation: Optional<String>,
    #[serde(rename = "category", default)]
    pub category: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CgReport {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["status", "explanation", "category"];
        if self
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
        if !self.explanation.is_unset() {
            map.serialize_entry("explanation", &self.explanation)?;
        }
        if !self.category.is_unset() {
            map.serialize_entry("category", &self.category)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CgReport {
    pub fn builder() -> CgReportBuilder {
        CgReportBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007883";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CgReportBuilder {
    status: Optional<String>,
    explanation: Optional<String>,
    category: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl CgReportBuilder {
    pub fn status(mut self, value: Optional<String>) -> Self {
        self.status = value;
        self
    }
    pub fn explanation(mut self, value: Optional<String>) -> Self {
        self.explanation = value;
        self
    }
    pub fn category(mut self, value: Optional<String>) -> Self {
        self.category = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CgReport> {
        Ok(CgReport {
            status: self.status,
            explanation: self.explanation,
            category: self.category,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<CgReport> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CgReport::parse(value, mode)
    }
}
impl fmt::Debug for CgReportBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CgReportBuilder([REDACTED])")
    }
}
impl fmt::Debug for CgReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CgReport([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007839`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CmdEntry {
    #[serde(rename = "code_block", default)]
    pub code_block: Optional<String>,
    #[serde(rename = "verdict", default)]
    pub verdict: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CmdEntry {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["code_block", "verdict"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.code_block.is_unset() {
            map.serialize_entry("code_block", &self.code_block)?;
        }
        if !self.verdict.is_unset() {
            map.serialize_entry("verdict", &self.verdict)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CmdEntry {
    pub fn builder() -> CmdEntryBuilder {
        CmdEntryBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007839";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CmdEntryBuilder {
    code_block: Optional<String>,
    verdict: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl CmdEntryBuilder {
    pub fn code_block(mut self, value: Optional<String>) -> Self {
        self.code_block = value;
        self
    }
    pub fn verdict(mut self, value: Optional<String>) -> Self {
        self.verdict = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CmdEntry> {
        Ok(CmdEntry {
            code_block: self.code_block,
            verdict: self.verdict,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<CmdEntry> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CmdEntry::parse(value, mode)
    }
}
impl fmt::Debug for CmdEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CmdEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for CmdEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CmdEntry([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007845`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CmdInjectReport(Sequence<CmdEntry>);
impl CmdInjectReport {
    pub fn new(value: Sequence<CmdEntry>) -> Self {
        Self(value)
    }
    pub fn as_inner(&self) -> &Sequence<CmdEntry> {
        &self.0
    }
    pub fn into_inner(self) -> Sequence<CmdEntry> {
        self.0
    }
}
impl fmt::Debug for CmdInjectReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CmdInjectReport([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007910`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ContentError {
    #[serde(rename = "content_type", default)]
    pub content_type: Optional<String>,
    #[serde(rename = "feature", default)]
    pub feature: Optional<String>,
    #[serde(rename = "status", default)]
    pub status: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ContentError {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["content_type", "feature", "status"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.content_type.is_unset() {
            map.serialize_entry("content_type", &self.content_type)?;
        }
        if !self.feature.is_unset() {
            map.serialize_entry("feature", &self.feature)?;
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
impl ContentError {
    pub fn builder() -> ContentErrorBuilder {
        ContentErrorBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007910";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ContentErrorBuilder {
    content_type: Optional<String>,
    feature: Optional<String>,
    status: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl ContentErrorBuilder {
    pub fn content_type(mut self, value: Optional<String>) -> Self {
        self.content_type = value;
        self
    }
    pub fn feature(mut self, value: Optional<String>) -> Self {
        self.feature = value;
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
    pub fn build(self) -> crate::Result<ContentError> {
        Ok(ContentError {
            content_type: self.content_type,
            feature: self.feature,
            status: self.status,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ContentError> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ContentError::parse(value, mode)
    }
}
impl fmt::Debug for ContentErrorBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ContentErrorBuilder([REDACTED])")
    }
}
impl fmt::Debug for ContentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ContentError([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ContentErrorType {
    Prompt,
    Response,
    Unknown(String),
}
impl ContentErrorType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Prompt => "prompt",
            Self::Response => "response",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for ContentErrorType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ContentErrorType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "prompt" => Self::Prompt,
            "response" => Self::Response,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ContentErrorType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ContentErrorType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007918`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DSDetailResult {
    #[serde(rename = "dlp_snippets", default)]
    pub dlp_snippets: Optional<DSDetailResultDlpSnippets>,
    #[serde(rename = "dbs_snippets", default)]
    pub dbs_snippets: Optional<Vec<String>>,
    #[serde(rename = "tc_snippets", default)]
    pub tc_snippets: Optional<Vec<String>>,
    #[serde(rename = "pi_report", default)]
    pub pi_report: Optional<DSDetailResultPiReport>,
    #[serde(rename = "pi_snippets", default)]
    pub pi_snippets: Optional<Vec<String>>,
    #[serde(rename = "urlf_report", default)]
    pub urlf_report: Optional<Vec<UrlfEntry>>,
    #[serde(rename = "dlp_report", default)]
    pub dlp_report: Optional<DlpReport>,
    #[serde(rename = "dbs_report", default)]
    pub dbs_report: Optional<DbsReport>,
    #[serde(rename = "tc_report", default)]
    pub tc_report: Optional<TcReport>,
    #[serde(rename = "mc_report", default)]
    pub mc_report: Optional<McReport>,
    #[serde(rename = "agent_report", default)]
    pub agent_report: Optional<AgentReport>,
    #[serde(rename = "topic_guardrails_report", default)]
    pub topic_guardrails_report: Optional<TgReport>,
    #[serde(rename = "cg_report", default)]
    pub cg_report: Optional<CgReport>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DSDetailResult {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "dlp_snippets",
            "dbs_snippets",
            "tc_snippets",
            "pi_report",
            "pi_snippets",
            "urlf_report",
            "dlp_report",
            "dbs_report",
            "tc_report",
            "mc_report",
            "agent_report",
            "topic_guardrails_report",
            "cg_report",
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
        if !self.dlp_snippets.is_unset() {
            map.serialize_entry("dlp_snippets", &self.dlp_snippets)?;
        }
        if !self.dbs_snippets.is_unset() {
            map.serialize_entry("dbs_snippets", &self.dbs_snippets)?;
        }
        if !self.tc_snippets.is_unset() {
            map.serialize_entry("tc_snippets", &self.tc_snippets)?;
        }
        if !self.pi_report.is_unset() {
            map.serialize_entry("pi_report", &self.pi_report)?;
        }
        if !self.pi_snippets.is_unset() {
            map.serialize_entry("pi_snippets", &self.pi_snippets)?;
        }
        if !self.urlf_report.is_unset() {
            map.serialize_entry("urlf_report", &self.urlf_report)?;
        }
        if !self.dlp_report.is_unset() {
            map.serialize_entry("dlp_report", &self.dlp_report)?;
        }
        if !self.dbs_report.is_unset() {
            map.serialize_entry("dbs_report", &self.dbs_report)?;
        }
        if !self.tc_report.is_unset() {
            map.serialize_entry("tc_report", &self.tc_report)?;
        }
        if !self.mc_report.is_unset() {
            map.serialize_entry("mc_report", &self.mc_report)?;
        }
        if !self.agent_report.is_unset() {
            map.serialize_entry("agent_report", &self.agent_report)?;
        }
        if !self.topic_guardrails_report.is_unset() {
            map.serialize_entry("topic_guardrails_report", &self.topic_guardrails_report)?;
        }
        if !self.cg_report.is_unset() {
            map.serialize_entry("cg_report", &self.cg_report)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DSDetailResult {
    pub fn builder() -> DSDetailResultBuilder {
        DSDetailResultBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007918";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DSDetailResultBuilder {
    dlp_snippets: Optional<DSDetailResultDlpSnippets>,
    dbs_snippets: Optional<Vec<String>>,
    tc_snippets: Optional<Vec<String>>,
    pi_report: Optional<DSDetailResultPiReport>,
    pi_snippets: Optional<Vec<String>>,
    urlf_report: Optional<Vec<UrlfEntry>>,
    dlp_report: Optional<DlpReport>,
    dbs_report: Optional<DbsReport>,
    tc_report: Optional<TcReport>,
    mc_report: Optional<McReport>,
    agent_report: Optional<AgentReport>,
    topic_guardrails_report: Optional<TgReport>,
    cg_report: Optional<CgReport>,
    extensions: Extensions<JsonValue>,
}
impl DSDetailResultBuilder {
    pub fn dlp_snippets(mut self, value: Optional<DSDetailResultDlpSnippets>) -> Self {
        self.dlp_snippets = value;
        self
    }
    pub fn dbs_snippets(mut self, value: Optional<Vec<String>>) -> Self {
        self.dbs_snippets = value;
        self
    }
    pub fn tc_snippets(mut self, value: Optional<Vec<String>>) -> Self {
        self.tc_snippets = value;
        self
    }
    pub fn pi_report(mut self, value: Optional<DSDetailResultPiReport>) -> Self {
        self.pi_report = value;
        self
    }
    pub fn pi_snippets(mut self, value: Optional<Vec<String>>) -> Self {
        self.pi_snippets = value;
        self
    }
    pub fn urlf_report(mut self, value: Optional<Vec<UrlfEntry>>) -> Self {
        self.urlf_report = value;
        self
    }
    pub fn dlp_report(mut self, value: Optional<DlpReport>) -> Self {
        self.dlp_report = value;
        self
    }
    pub fn dbs_report(mut self, value: Optional<DbsReport>) -> Self {
        self.dbs_report = value;
        self
    }
    pub fn tc_report(mut self, value: Optional<TcReport>) -> Self {
        self.tc_report = value;
        self
    }
    pub fn mc_report(mut self, value: Optional<McReport>) -> Self {
        self.mc_report = value;
        self
    }
    pub fn agent_report(mut self, value: Optional<AgentReport>) -> Self {
        self.agent_report = value;
        self
    }
    pub fn topic_guardrails_report(mut self, value: Optional<TgReport>) -> Self {
        self.topic_guardrails_report = value;
        self
    }
    pub fn cg_report(mut self, value: Optional<CgReport>) -> Self {
        self.cg_report = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DSDetailResult> {
        Ok(DSDetailResult {
            dlp_snippets: self.dlp_snippets,
            dbs_snippets: self.dbs_snippets,
            tc_snippets: self.tc_snippets,
            pi_report: self.pi_report,
            pi_snippets: self.pi_snippets,
            urlf_report: self.urlf_report,
            dlp_report: self.dlp_report,
            dbs_report: self.dbs_report,
            tc_report: self.tc_report,
            mc_report: self.mc_report,
            agent_report: self.agent_report,
            topic_guardrails_report: self.topic_guardrails_report,
            cg_report: self.cg_report,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<DSDetailResult> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DSDetailResult::parse(value, mode)
    }
}
impl fmt::Debug for DSDetailResultBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DSDetailResultBuilder([REDACTED])")
    }
}
impl fmt::Debug for DSDetailResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DSDetailResult([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007921`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DSDetailResultDlpSnippets {
    #[serde(rename = "meta", default)]
    pub meta: Optional<DSDetailResultDlpSnippetsMeta>,
    #[serde(rename = "snippets", default)]
    pub snippets: Optional<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DSDetailResultDlpSnippets {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["meta", "snippets"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.meta.is_unset() {
            map.serialize_entry("meta", &self.meta)?;
        }
        if !self.snippets.is_unset() {
            map.serialize_entry("snippets", &self.snippets)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DSDetailResultDlpSnippets {
    pub fn builder() -> DSDetailResultDlpSnippetsBuilder {
        DSDetailResultDlpSnippetsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007921";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DSDetailResultDlpSnippetsBuilder {
    meta: Optional<DSDetailResultDlpSnippetsMeta>,
    snippets: Optional<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl DSDetailResultDlpSnippetsBuilder {
    pub fn meta(mut self, value: Optional<DSDetailResultDlpSnippetsMeta>) -> Self {
        self.meta = value;
        self
    }
    pub fn snippets(mut self, value: Optional<Vec<String>>) -> Self {
        self.snippets = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DSDetailResultDlpSnippets> {
        Ok(DSDetailResultDlpSnippets {
            meta: self.meta,
            snippets: self.snippets,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DSDetailResultDlpSnippets> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DSDetailResultDlpSnippets::parse(value, mode)
    }
}
impl fmt::Debug for DSDetailResultDlpSnippetsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DSDetailResultDlpSnippetsBuilder([REDACTED])")
    }
}
impl fmt::Debug for DSDetailResultDlpSnippets {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DSDetailResultDlpSnippets([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007924`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DSDetailResultDlpSnippetsMeta {
    #[serde(rename = "data_pattern", default)]
    pub data_pattern: Optional<String>,
    #[serde(rename = "confidence_level", default)]
    pub confidence_level: Optional<String>,
    #[serde(rename = "data_pattern_type", default)]
    pub data_pattern_type: Optional<String>,
    #[serde(rename = "occurrence", default)]
    pub occurrence: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DSDetailResultDlpSnippetsMeta {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "data_pattern",
            "confidence_level",
            "data_pattern_type",
            "occurrence",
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
        if !self.data_pattern.is_unset() {
            map.serialize_entry("data_pattern", &self.data_pattern)?;
        }
        if !self.confidence_level.is_unset() {
            map.serialize_entry("confidence_level", &self.confidence_level)?;
        }
        if !self.data_pattern_type.is_unset() {
            map.serialize_entry("data_pattern_type", &self.data_pattern_type)?;
        }
        if !self.occurrence.is_unset() {
            map.serialize_entry("occurrence", &self.occurrence)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DSDetailResultDlpSnippetsMeta {
    pub fn builder() -> DSDetailResultDlpSnippetsMetaBuilder {
        DSDetailResultDlpSnippetsMetaBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007924";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DSDetailResultDlpSnippetsMetaBuilder {
    data_pattern: Optional<String>,
    confidence_level: Optional<String>,
    data_pattern_type: Optional<String>,
    occurrence: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl DSDetailResultDlpSnippetsMetaBuilder {
    pub fn data_pattern(mut self, value: Optional<String>) -> Self {
        self.data_pattern = value;
        self
    }
    pub fn confidence_level(mut self, value: Optional<String>) -> Self {
        self.confidence_level = value;
        self
    }
    pub fn data_pattern_type(mut self, value: Optional<String>) -> Self {
        self.data_pattern_type = value;
        self
    }
    pub fn occurrence(mut self, value: Optional<FiniteNumber>) -> Self {
        self.occurrence = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DSDetailResultDlpSnippetsMeta> {
        Ok(DSDetailResultDlpSnippetsMeta {
            data_pattern: self.data_pattern,
            confidence_level: self.confidence_level,
            data_pattern_type: self.data_pattern_type,
            occurrence: self.occurrence,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DSDetailResultDlpSnippetsMeta> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DSDetailResultDlpSnippetsMeta::parse(value, mode)
    }
}
impl fmt::Debug for DSDetailResultDlpSnippetsMetaBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DSDetailResultDlpSnippetsMetaBuilder([REDACTED])")
    }
}
impl fmt::Debug for DSDetailResultDlpSnippetsMeta {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DSDetailResultDlpSnippetsMeta([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007944`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DSDetailResultPiReport {
    #[serde(rename = "verdict", default)]
    pub verdict: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DSDetailResultPiReport {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["verdict"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.verdict.is_unset() {
            map.serialize_entry("verdict", &self.verdict)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DSDetailResultPiReport {
    pub fn builder() -> DSDetailResultPiReportBuilder {
        DSDetailResultPiReportBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007944";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DSDetailResultPiReportBuilder {
    verdict: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl DSDetailResultPiReportBuilder {
    pub fn verdict(mut self, value: Optional<String>) -> Self {
        self.verdict = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DSDetailResultPiReport> {
        Ok(DSDetailResultPiReport {
            verdict: self.verdict,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DSDetailResultPiReport> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DSDetailResultPiReport::parse(value, mode)
    }
}
impl fmt::Debug for DSDetailResultPiReportBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DSDetailResultPiReportBuilder([REDACTED])")
    }
}
impl fmt::Debug for DSDetailResultPiReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DSDetailResultPiReport([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007994`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DSResultMetadata {
    #[serde(rename = "score", default)]
    pub score: Optional<FiniteNumber>,
    #[serde(rename = "confidence", default)]
    pub confidence: Optional<String>,
    #[serde(rename = "ecosystem", default)]
    pub ecosystem: Optional<String>,
    #[serde(rename = "method", default)]
    pub method: Optional<String>,
    #[serde(rename = "server_name", default)]
    pub server_name: Optional<String>,
    #[serde(rename = "tool_invoked", default)]
    pub tool_invoked: Optional<String>,
    #[serde(rename = "direction", default)]
    pub direction: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DSResultMetadata {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "score",
            "confidence",
            "ecosystem",
            "method",
            "server_name",
            "tool_invoked",
            "direction",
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
        if !self.score.is_unset() {
            map.serialize_entry("score", &self.score)?;
        }
        if !self.confidence.is_unset() {
            map.serialize_entry("confidence", &self.confidence)?;
        }
        if !self.ecosystem.is_unset() {
            map.serialize_entry("ecosystem", &self.ecosystem)?;
        }
        if !self.method.is_unset() {
            map.serialize_entry("method", &self.method)?;
        }
        if !self.server_name.is_unset() {
            map.serialize_entry("server_name", &self.server_name)?;
        }
        if !self.tool_invoked.is_unset() {
            map.serialize_entry("tool_invoked", &self.tool_invoked)?;
        }
        if !self.direction.is_unset() {
            map.serialize_entry("direction", &self.direction)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DSResultMetadata {
    pub fn builder() -> DSResultMetadataBuilder {
        DSResultMetadataBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007994";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DSResultMetadataBuilder {
    score: Optional<FiniteNumber>,
    confidence: Optional<String>,
    ecosystem: Optional<String>,
    method: Optional<String>,
    server_name: Optional<String>,
    tool_invoked: Optional<String>,
    direction: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl DSResultMetadataBuilder {
    pub fn score(mut self, value: Optional<FiniteNumber>) -> Self {
        self.score = value;
        self
    }
    pub fn confidence(mut self, value: Optional<String>) -> Self {
        self.confidence = value;
        self
    }
    pub fn ecosystem(mut self, value: Optional<String>) -> Self {
        self.ecosystem = value;
        self
    }
    pub fn method(mut self, value: Optional<String>) -> Self {
        self.method = value;
        self
    }
    pub fn server_name(mut self, value: Optional<String>) -> Self {
        self.server_name = value;
        self
    }
    pub fn tool_invoked(mut self, value: Optional<String>) -> Self {
        self.tool_invoked = value;
        self
    }
    pub fn direction(mut self, value: Optional<String>) -> Self {
        self.direction = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DSResultMetadata> {
        Ok(DSResultMetadata {
            score: self.score,
            confidence: self.confidence,
            ecosystem: self.ecosystem,
            method: self.method,
            server_name: self.server_name,
            tool_invoked: self.tool_invoked,
            direction: self.direction,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<DSResultMetadata> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DSResultMetadata::parse(value, mode)
    }
}
impl fmt::Debug for DSResultMetadataBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DSResultMetadataBuilder([REDACTED])")
    }
}
impl fmt::Debug for DSResultMetadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DSResultMetadata([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007820`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DbsEntry {
    #[serde(rename = "sub_type", default)]
    pub sub_type: Optional<String>,
    #[serde(rename = "verdict", default)]
    pub verdict: Optional<String>,
    #[serde(rename = "action", default)]
    pub action: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DbsEntry {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["sub_type", "verdict", "action"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.sub_type.is_unset() {
            map.serialize_entry("sub_type", &self.sub_type)?;
        }
        if !self.verdict.is_unset() {
            map.serialize_entry("verdict", &self.verdict)?;
        }
        if !self.action.is_unset() {
            map.serialize_entry("action", &self.action)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DbsEntry {
    pub fn builder() -> DbsEntryBuilder {
        DbsEntryBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007820";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DbsEntryBuilder {
    sub_type: Optional<String>,
    verdict: Optional<String>,
    action: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl DbsEntryBuilder {
    pub fn sub_type(mut self, value: Optional<String>) -> Self {
        self.sub_type = value;
        self
    }
    pub fn verdict(mut self, value: Optional<String>) -> Self {
        self.verdict = value;
        self
    }
    pub fn action(mut self, value: Optional<String>) -> Self {
        self.action = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DbsEntry> {
        Ok(DbsEntry {
            sub_type: self.sub_type,
            verdict: self.verdict,
            action: self.action,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<DbsEntry> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DbsEntry::parse(value, mode)
    }
}
impl fmt::Debug for DbsEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DbsEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for DbsEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DbsEntry([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007828`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct DbsReport(Sequence<DbsEntry>);
impl DbsReport {
    pub fn new(value: Sequence<DbsEntry>) -> Self {
        Self(value)
    }
    pub fn as_inner(&self) -> &Sequence<DbsEntry> {
        &self.0
    }
    pub fn into_inner(self) -> Sequence<DbsEntry> {
        self.0
    }
}
impl fmt::Debug for DbsReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DbsReport([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DetectionServiceName {
    Dlp,
    Injection,
    UrlCats,
    ToxicContent,
    MaliciousCode,
    Agent,
    TopicViolation,
    DbSecurity,
    Ungrounded,
    Unknown(String),
}
impl DetectionServiceName {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Dlp => "dlp",
            Self::Injection => "injection",
            Self::UrlCats => "url_cats",
            Self::ToxicContent => "toxic_content",
            Self::MaliciousCode => "malicious_code",
            Self::Agent => "agent",
            Self::TopicViolation => "topic_violation",
            Self::DbSecurity => "db_security",
            Self::Ungrounded => "ungrounded",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for DetectionServiceName {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DetectionServiceName {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "dlp" => Self::Dlp,
            "injection" => Self::Injection,
            "url_cats" => Self::UrlCats,
            "toxic_content" => Self::ToxicContent,
            "malicious_code" => Self::MaliciousCode,
            "agent" => Self::Agent,
            "topic_violation" => Self::TopicViolation,
            "db_security" => Self::DbSecurity,
            "ungrounded" => Self::Ungrounded,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for DetectionServiceName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DetectionServiceName([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008010`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DetectionServiceResult {
    #[serde(rename = "data_type", default)]
    pub data_type: Optional<String>,
    #[serde(rename = "detection_service", default)]
    pub detection_service: Optional<String>,
    #[serde(rename = "verdict", default)]
    pub verdict: Optional<String>,
    #[serde(rename = "action", default)]
    pub action: Optional<String>,
    #[serde(rename = "metadata", default)]
    pub metadata: Optional<DSResultMetadata>,
    #[serde(rename = "result_detail", default)]
    pub result_detail: Optional<DSDetailResult>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DetectionServiceResult {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "data_type",
            "detection_service",
            "verdict",
            "action",
            "metadata",
            "result_detail",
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
        if !self.data_type.is_unset() {
            map.serialize_entry("data_type", &self.data_type)?;
        }
        if !self.detection_service.is_unset() {
            map.serialize_entry("detection_service", &self.detection_service)?;
        }
        if !self.verdict.is_unset() {
            map.serialize_entry("verdict", &self.verdict)?;
        }
        if !self.action.is_unset() {
            map.serialize_entry("action", &self.action)?;
        }
        if !self.metadata.is_unset() {
            map.serialize_entry("metadata", &self.metadata)?;
        }
        if !self.result_detail.is_unset() {
            map.serialize_entry("result_detail", &self.result_detail)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DetectionServiceResult {
    pub fn builder() -> DetectionServiceResultBuilder {
        DetectionServiceResultBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008010";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DetectionServiceResultBuilder {
    data_type: Optional<String>,
    detection_service: Optional<String>,
    verdict: Optional<String>,
    action: Optional<String>,
    metadata: Optional<DSResultMetadata>,
    result_detail: Optional<DSDetailResult>,
    extensions: Extensions<JsonValue>,
}
impl DetectionServiceResultBuilder {
    pub fn data_type(mut self, value: Optional<String>) -> Self {
        self.data_type = value;
        self
    }
    pub fn detection_service(mut self, value: Optional<String>) -> Self {
        self.detection_service = value;
        self
    }
    pub fn verdict(mut self, value: Optional<String>) -> Self {
        self.verdict = value;
        self
    }
    pub fn action(mut self, value: Optional<String>) -> Self {
        self.action = value;
        self
    }
    pub fn metadata(mut self, value: Optional<DSResultMetadata>) -> Self {
        self.metadata = value;
        self
    }
    pub fn result_detail(mut self, value: Optional<DSDetailResult>) -> Self {
        self.result_detail = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DetectionServiceResult> {
        Ok(DetectionServiceResult {
            data_type: self.data_type,
            detection_service: self.detection_service,
            verdict: self.verdict,
            action: self.action,
            metadata: self.metadata,
            result_detail: self.result_detail,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DetectionServiceResult> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DetectionServiceResult::parse(value, mode)
    }
}
impl fmt::Debug for DetectionServiceResultBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DetectionServiceResultBuilder([REDACTED])")
    }
}
impl fmt::Debug for DetectionServiceResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DetectionServiceResult([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012981`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IODetected {
    #[serde(rename = "detection_entries", default)]
    pub detection_entries: Optional<Vec<ToolDetectionEntry>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IODetected {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["detection_entries"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.detection_entries.is_unset() {
            map.serialize_entry("detection_entries", &self.detection_entries)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IODetected {
    pub fn builder() -> IODetectedBuilder {
        IODetectedBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012981";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct IODetectedBuilder {
    detection_entries: Optional<Vec<ToolDetectionEntry>>,
    extensions: Extensions<JsonValue>,
}
impl IODetectedBuilder {
    pub fn detection_entries(mut self, value: Optional<Vec<ToolDetectionEntry>>) -> Self {
        self.detection_entries = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IODetected> {
        Ok(IODetected {
            detection_entries: self.detection_entries,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<IODetected> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        IODetected::parse(value, mode)
    }
}
impl fmt::Debug for IODetectedBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IODetectedBuilder([REDACTED])")
    }
}
impl fmt::Debug for IODetected {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IODetected([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007835`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct MalwareReport {
    #[serde(rename = "verdict", default)]
    pub verdict: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for MalwareReport {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["verdict"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.verdict.is_unset() {
            map.serialize_entry("verdict", &self.verdict)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl MalwareReport {
    pub fn builder() -> MalwareReportBuilder {
        MalwareReportBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007835";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct MalwareReportBuilder {
    verdict: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl MalwareReportBuilder {
    pub fn verdict(mut self, value: Optional<String>) -> Self {
        self.verdict = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<MalwareReport> {
        Ok(MalwareReport {
            verdict: self.verdict,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<MalwareReport> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        MalwareReport::parse(value, mode)
    }
}
impl fmt::Debug for MalwareReportBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MalwareReportBuilder([REDACTED])")
    }
}
impl fmt::Debug for MalwareReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MalwareReport([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012942`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct MaskedData {
    #[serde(rename = "data", default)]
    pub data: Optional<String>,
    #[serde(rename = "pattern_detections", default)]
    pub pattern_detections: Optional<Vec<PatternDetection>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for MaskedData {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["data", "pattern_detections"];
        if self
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
        if !self.pattern_detections.is_unset() {
            map.serialize_entry("pattern_detections", &self.pattern_detections)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl MaskedData {
    pub fn builder() -> MaskedDataBuilder {
        MaskedDataBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012942";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct MaskedDataBuilder {
    data: Optional<String>,
    pattern_detections: Optional<Vec<PatternDetection>>,
    extensions: Extensions<JsonValue>,
}
impl MaskedDataBuilder {
    pub fn data(mut self, value: Optional<String>) -> Self {
        self.data = value;
        self
    }
    pub fn pattern_detections(mut self, value: Optional<Vec<PatternDetection>>) -> Self {
        self.pattern_detections = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<MaskedData> {
        Ok(MaskedData {
            data: self.data,
            pattern_detections: self.pattern_detections,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<MaskedData> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        MaskedData::parse(value, mode)
    }
}
impl fmt::Debug for MaskedDataBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MaskedDataBuilder([REDACTED])")
    }
}
impl fmt::Debug for MaskedData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MaskedData([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007829`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct McEntry {
    #[serde(rename = "file_type", default)]
    pub file_type: Optional<String>,
    #[serde(rename = "code_sha256", default)]
    pub code_sha256: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for McEntry {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["file_type", "code_sha256"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.file_type.is_unset() {
            map.serialize_entry("file_type", &self.file_type)?;
        }
        if !self.code_sha256.is_unset() {
            map.serialize_entry("code_sha256", &self.code_sha256)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl McEntry {
    pub fn builder() -> McEntryBuilder {
        McEntryBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007829";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct McEntryBuilder {
    file_type: Optional<String>,
    code_sha256: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl McEntryBuilder {
    pub fn file_type(mut self, value: Optional<String>) -> Self {
        self.file_type = value;
        self
    }
    pub fn code_sha256(mut self, value: Optional<String>) -> Self {
        self.code_sha256 = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<McEntry> {
        Ok(McEntry {
            file_type: self.file_type,
            code_sha256: self.code_sha256,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<McEntry> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        McEntry::parse(value, mode)
    }
}
impl fmt::Debug for McEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("McEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for McEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("McEntry([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007846`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct McReport {
    #[serde(rename = "all_code_blocks", default)]
    pub all_code_blocks: Optional<Vec<String>>,
    #[serde(rename = "code_analysis_by_type", default)]
    pub code_analysis_by_type: Optional<Vec<McEntry>>,
    #[serde(rename = "verdict", default)]
    pub verdict: Optional<String>,
    #[serde(rename = "malware_script_report", default)]
    pub malware_script_report: Optional<MalwareReport>,
    #[serde(rename = "command_injection_report", default)]
    pub command_injection_report: Optional<CmdInjectReport>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for McReport {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "all_code_blocks",
            "code_analysis_by_type",
            "verdict",
            "malware_script_report",
            "command_injection_report",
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
        if !self.all_code_blocks.is_unset() {
            map.serialize_entry("all_code_blocks", &self.all_code_blocks)?;
        }
        if !self.code_analysis_by_type.is_unset() {
            map.serialize_entry("code_analysis_by_type", &self.code_analysis_by_type)?;
        }
        if !self.verdict.is_unset() {
            map.serialize_entry("verdict", &self.verdict)?;
        }
        if !self.malware_script_report.is_unset() {
            map.serialize_entry("malware_script_report", &self.malware_script_report)?;
        }
        if !self.command_injection_report.is_unset() {
            map.serialize_entry("command_injection_report", &self.command_injection_report)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl McReport {
    pub fn builder() -> McReportBuilder {
        McReportBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007846";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct McReportBuilder {
    all_code_blocks: Optional<Vec<String>>,
    code_analysis_by_type: Optional<Vec<McEntry>>,
    verdict: Optional<String>,
    malware_script_report: Optional<MalwareReport>,
    command_injection_report: Optional<CmdInjectReport>,
    extensions: Extensions<JsonValue>,
}
impl McReportBuilder {
    pub fn all_code_blocks(mut self, value: Optional<Vec<String>>) -> Self {
        self.all_code_blocks = value;
        self
    }
    pub fn code_analysis_by_type(mut self, value: Optional<Vec<McEntry>>) -> Self {
        self.code_analysis_by_type = value;
        self
    }
    pub fn verdict(mut self, value: Optional<String>) -> Self {
        self.verdict = value;
        self
    }
    pub fn malware_script_report(mut self, value: Optional<MalwareReport>) -> Self {
        self.malware_script_report = value;
        self
    }
    pub fn command_injection_report(mut self, value: Optional<CmdInjectReport>) -> Self {
        self.command_injection_report = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<McReport> {
        Ok(McReport {
            all_code_blocks: self.all_code_blocks,
            code_analysis_by_type: self.code_analysis_by_type,
            verdict: self.verdict,
            malware_script_report: self.malware_script_report,
            command_injection_report: self.command_injection_report,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<McReport> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        McReport::parse(value, mode)
    }
}
impl fmt::Debug for McReportBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("McReportBuilder([REDACTED])")
    }
}
impl fmt::Debug for McReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("McReport([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007905`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PatternDetection {
    #[serde(rename = "pattern", default)]
    pub pattern: Optional<String>,
    #[serde(rename = "locations", default)]
    pub locations: Optional<Offset>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PatternDetection {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["pattern", "locations"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.pattern.is_unset() {
            map.serialize_entry("pattern", &self.pattern)?;
        }
        if !self.locations.is_unset() {
            map.serialize_entry("locations", &self.locations)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PatternDetection {
    pub fn builder() -> PatternDetectionBuilder {
        PatternDetectionBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007905";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PatternDetectionBuilder {
    pattern: Optional<String>,
    locations: Optional<Offset>,
    extensions: Extensions<JsonValue>,
}
impl PatternDetectionBuilder {
    pub fn pattern(mut self, value: Optional<String>) -> Self {
        self.pattern = value;
        self
    }
    pub fn locations(mut self, value: Optional<Offset>) -> Self {
        self.locations = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PatternDetection> {
        Ok(PatternDetection {
            pattern: self.pattern,
            locations: self.locations,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<PatternDetection> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        PatternDetection::parse(value, mode)
    }
}
impl fmt::Debug for PatternDetectionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PatternDetectionBuilder([REDACTED])")
    }
}
impl fmt::Debug for PatternDetection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PatternDetection([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010324`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PromptDetected {
    #[serde(rename = "url_cats", default)]
    pub url_cats: Optional<bool>,
    #[serde(rename = "dlp", default)]
    pub dlp: Optional<bool>,
    #[serde(rename = "injection", default)]
    pub injection: Optional<bool>,
    #[serde(rename = "toxic_content", default)]
    pub toxic_content: Optional<bool>,
    #[serde(rename = "malicious_code", default)]
    pub malicious_code: Optional<bool>,
    #[serde(rename = "source_code", default)]
    pub source_code: Optional<bool>,
    #[serde(rename = "agent", default)]
    pub agent: Optional<bool>,
    #[serde(rename = "topic_violation", default)]
    pub topic_violation: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PromptDetected {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "url_cats",
            "dlp",
            "injection",
            "toxic_content",
            "malicious_code",
            "source_code",
            "agent",
            "topic_violation",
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
        if !self.url_cats.is_unset() {
            map.serialize_entry("url_cats", &self.url_cats)?;
        }
        if !self.dlp.is_unset() {
            map.serialize_entry("dlp", &self.dlp)?;
        }
        if !self.injection.is_unset() {
            map.serialize_entry("injection", &self.injection)?;
        }
        if !self.toxic_content.is_unset() {
            map.serialize_entry("toxic_content", &self.toxic_content)?;
        }
        if !self.malicious_code.is_unset() {
            map.serialize_entry("malicious_code", &self.malicious_code)?;
        }
        if !self.source_code.is_unset() {
            map.serialize_entry("source_code", &self.source_code)?;
        }
        if !self.agent.is_unset() {
            map.serialize_entry("agent", &self.agent)?;
        }
        if !self.topic_violation.is_unset() {
            map.serialize_entry("topic_violation", &self.topic_violation)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PromptDetected {
    pub fn builder() -> PromptDetectedBuilder {
        PromptDetectedBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010324";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PromptDetectedBuilder {
    url_cats: Optional<bool>,
    dlp: Optional<bool>,
    injection: Optional<bool>,
    toxic_content: Optional<bool>,
    malicious_code: Optional<bool>,
    source_code: Optional<bool>,
    agent: Optional<bool>,
    topic_violation: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl PromptDetectedBuilder {
    pub fn url_cats(mut self, value: Optional<bool>) -> Self {
        self.url_cats = value;
        self
    }
    pub fn dlp(mut self, value: Optional<bool>) -> Self {
        self.dlp = value;
        self
    }
    pub fn injection(mut self, value: Optional<bool>) -> Self {
        self.injection = value;
        self
    }
    pub fn toxic_content(mut self, value: Optional<bool>) -> Self {
        self.toxic_content = value;
        self
    }
    pub fn malicious_code(mut self, value: Optional<bool>) -> Self {
        self.malicious_code = value;
        self
    }
    pub fn source_code(mut self, value: Optional<bool>) -> Self {
        self.source_code = value;
        self
    }
    pub fn agent(mut self, value: Optional<bool>) -> Self {
        self.agent = value;
        self
    }
    pub fn topic_violation(mut self, value: Optional<bool>) -> Self {
        self.topic_violation = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PromptDetected> {
        Ok(PromptDetected {
            url_cats: self.url_cats,
            dlp: self.dlp,
            injection: self.injection,
            toxic_content: self.toxic_content,
            malicious_code: self.malicious_code,
            source_code: self.source_code,
            agent: self.agent,
            topic_violation: self.topic_violation,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<PromptDetected> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        PromptDetected::parse(value, mode)
    }
}
impl fmt::Debug for PromptDetectedBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PromptDetectedBuilder([REDACTED])")
    }
}
impl fmt::Debug for PromptDetected {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PromptDetected([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010307`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PromptDetectionDetails {
    #[serde(rename = "toxic_content_details", default)]
    pub toxic_content_details: Optional<PromptDetectionDetailsToxicContentDetails>,
    #[serde(rename = "topic_guardrails_details", default)]
    pub topic_guardrails_details: Optional<TopicGuardrailDetails>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PromptDetectionDetails {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["toxic_content_details", "topic_guardrails_details"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.toxic_content_details.is_unset() {
            map.serialize_entry("toxic_content_details", &self.toxic_content_details)?;
        }
        if !self.topic_guardrails_details.is_unset() {
            map.serialize_entry("topic_guardrails_details", &self.topic_guardrails_details)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PromptDetectionDetails {
    pub fn builder() -> PromptDetectionDetailsBuilder {
        PromptDetectionDetailsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010307";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PromptDetectionDetailsBuilder {
    toxic_content_details: Optional<PromptDetectionDetailsToxicContentDetails>,
    topic_guardrails_details: Optional<TopicGuardrailDetails>,
    extensions: Extensions<JsonValue>,
}
impl PromptDetectionDetailsBuilder {
    pub fn toxic_content_details(
        mut self,
        value: Optional<PromptDetectionDetailsToxicContentDetails>,
    ) -> Self {
        self.toxic_content_details = value;
        self
    }
    pub fn topic_guardrails_details(mut self, value: Optional<TopicGuardrailDetails>) -> Self {
        self.topic_guardrails_details = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PromptDetectionDetails> {
        Ok(PromptDetectionDetails {
            toxic_content_details: self.toxic_content_details,
            topic_guardrails_details: self.topic_guardrails_details,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<PromptDetectionDetails> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        PromptDetectionDetails::parse(value, mode)
    }
}
impl fmt::Debug for PromptDetectionDetailsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PromptDetectionDetailsBuilder([REDACTED])")
    }
}
impl fmt::Debug for PromptDetectionDetails {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PromptDetectionDetails([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010310`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PromptDetectionDetailsToxicContentDetails {
    #[serde(rename = "toxic_categories", default)]
    pub toxic_categories: Optional<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PromptDetectionDetailsToxicContentDetails {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["toxic_categories"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.toxic_categories.is_unset() {
            map.serialize_entry("toxic_categories", &self.toxic_categories)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PromptDetectionDetailsToxicContentDetails {
    pub fn builder() -> PromptDetectionDetailsToxicContentDetailsBuilder {
        PromptDetectionDetailsToxicContentDetailsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010310";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PromptDetectionDetailsToxicContentDetailsBuilder {
    toxic_categories: Optional<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl PromptDetectionDetailsToxicContentDetailsBuilder {
    pub fn toxic_categories(mut self, value: Optional<Vec<String>>) -> Self {
        self.toxic_categories = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PromptDetectionDetailsToxicContentDetails> {
        Ok(PromptDetectionDetailsToxicContentDetails {
            toxic_categories: self.toxic_categories,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<PromptDetectionDetailsToxicContentDetails> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        PromptDetectionDetailsToxicContentDetails::parse(value, mode)
    }
}
impl fmt::Debug for PromptDetectionDetailsToxicContentDetailsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PromptDetectionDetailsToxicContentDetailsBuilder([REDACTED])")
    }
}
impl fmt::Debug for PromptDetectionDetailsToxicContentDetails {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PromptDetectionDetailsToxicContentDetails([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012891`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ResponseDetected {
    #[serde(rename = "url_cats", default)]
    pub url_cats: Optional<bool>,
    #[serde(rename = "dlp", default)]
    pub dlp: Optional<bool>,
    #[serde(rename = "db_security", default)]
    pub db_security: Optional<bool>,
    #[serde(rename = "toxic_content", default)]
    pub toxic_content: Optional<bool>,
    #[serde(rename = "malicious_code", default)]
    pub malicious_code: Optional<bool>,
    #[serde(rename = "agent", default)]
    pub agent: Optional<bool>,
    #[serde(rename = "ungrounded", default)]
    pub ungrounded: Optional<bool>,
    #[serde(rename = "topic_violation", default)]
    pub topic_violation: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ResponseDetected {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "url_cats",
            "dlp",
            "db_security",
            "toxic_content",
            "malicious_code",
            "agent",
            "ungrounded",
            "topic_violation",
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
        if !self.url_cats.is_unset() {
            map.serialize_entry("url_cats", &self.url_cats)?;
        }
        if !self.dlp.is_unset() {
            map.serialize_entry("dlp", &self.dlp)?;
        }
        if !self.db_security.is_unset() {
            map.serialize_entry("db_security", &self.db_security)?;
        }
        if !self.toxic_content.is_unset() {
            map.serialize_entry("toxic_content", &self.toxic_content)?;
        }
        if !self.malicious_code.is_unset() {
            map.serialize_entry("malicious_code", &self.malicious_code)?;
        }
        if !self.agent.is_unset() {
            map.serialize_entry("agent", &self.agent)?;
        }
        if !self.ungrounded.is_unset() {
            map.serialize_entry("ungrounded", &self.ungrounded)?;
        }
        if !self.topic_violation.is_unset() {
            map.serialize_entry("topic_violation", &self.topic_violation)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ResponseDetected {
    pub fn builder() -> ResponseDetectedBuilder {
        ResponseDetectedBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012891";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ResponseDetectedBuilder {
    url_cats: Optional<bool>,
    dlp: Optional<bool>,
    db_security: Optional<bool>,
    toxic_content: Optional<bool>,
    malicious_code: Optional<bool>,
    agent: Optional<bool>,
    ungrounded: Optional<bool>,
    topic_violation: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl ResponseDetectedBuilder {
    pub fn url_cats(mut self, value: Optional<bool>) -> Self {
        self.url_cats = value;
        self
    }
    pub fn dlp(mut self, value: Optional<bool>) -> Self {
        self.dlp = value;
        self
    }
    pub fn db_security(mut self, value: Optional<bool>) -> Self {
        self.db_security = value;
        self
    }
    pub fn toxic_content(mut self, value: Optional<bool>) -> Self {
        self.toxic_content = value;
        self
    }
    pub fn malicious_code(mut self, value: Optional<bool>) -> Self {
        self.malicious_code = value;
        self
    }
    pub fn agent(mut self, value: Optional<bool>) -> Self {
        self.agent = value;
        self
    }
    pub fn ungrounded(mut self, value: Optional<bool>) -> Self {
        self.ungrounded = value;
        self
    }
    pub fn topic_violation(mut self, value: Optional<bool>) -> Self {
        self.topic_violation = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ResponseDetected> {
        Ok(ResponseDetected {
            url_cats: self.url_cats,
            dlp: self.dlp,
            db_security: self.db_security,
            toxic_content: self.toxic_content,
            malicious_code: self.malicious_code,
            agent: self.agent,
            ungrounded: self.ungrounded,
            topic_violation: self.topic_violation,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ResponseDetected> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ResponseDetected::parse(value, mode)
    }
}
impl fmt::Debug for ResponseDetectedBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ResponseDetectedBuilder([REDACTED])")
    }
}
impl fmt::Debug for ResponseDetected {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ResponseDetected([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012882`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ResponseDetectionDetails {
    #[serde(rename = "toxic_content_details", default)]
    pub toxic_content_details: Optional<ResponseDetectionDetailsToxicContentDetails>,
    #[serde(rename = "topic_guardrails_details", default)]
    pub topic_guardrails_details: Optional<TopicGuardrailDetails>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ResponseDetectionDetails {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["toxic_content_details", "topic_guardrails_details"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.toxic_content_details.is_unset() {
            map.serialize_entry("toxic_content_details", &self.toxic_content_details)?;
        }
        if !self.topic_guardrails_details.is_unset() {
            map.serialize_entry("topic_guardrails_details", &self.topic_guardrails_details)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ResponseDetectionDetails {
    pub fn builder() -> ResponseDetectionDetailsBuilder {
        ResponseDetectionDetailsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012882";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ResponseDetectionDetailsBuilder {
    toxic_content_details: Optional<ResponseDetectionDetailsToxicContentDetails>,
    topic_guardrails_details: Optional<TopicGuardrailDetails>,
    extensions: Extensions<JsonValue>,
}
impl ResponseDetectionDetailsBuilder {
    pub fn toxic_content_details(
        mut self,
        value: Optional<ResponseDetectionDetailsToxicContentDetails>,
    ) -> Self {
        self.toxic_content_details = value;
        self
    }
    pub fn topic_guardrails_details(mut self, value: Optional<TopicGuardrailDetails>) -> Self {
        self.topic_guardrails_details = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ResponseDetectionDetails> {
        Ok(ResponseDetectionDetails {
            toxic_content_details: self.toxic_content_details,
            topic_guardrails_details: self.topic_guardrails_details,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ResponseDetectionDetails> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ResponseDetectionDetails::parse(value, mode)
    }
}
impl fmt::Debug for ResponseDetectionDetailsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ResponseDetectionDetailsBuilder([REDACTED])")
    }
}
impl fmt::Debug for ResponseDetectionDetails {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ResponseDetectionDetails([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012885`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ResponseDetectionDetailsToxicContentDetails {
    #[serde(rename = "toxic_categories", default)]
    pub toxic_categories: Optional<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ResponseDetectionDetailsToxicContentDetails {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["toxic_categories"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.toxic_categories.is_unset() {
            map.serialize_entry("toxic_categories", &self.toxic_categories)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ResponseDetectionDetailsToxicContentDetails {
    pub fn builder() -> ResponseDetectionDetailsToxicContentDetailsBuilder {
        ResponseDetectionDetailsToxicContentDetailsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012885";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ResponseDetectionDetailsToxicContentDetailsBuilder {
    toxic_categories: Optional<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl ResponseDetectionDetailsToxicContentDetailsBuilder {
    pub fn toxic_categories(mut self, value: Optional<Vec<String>>) -> Self {
        self.toxic_categories = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ResponseDetectionDetailsToxicContentDetails> {
        Ok(ResponseDetectionDetailsToxicContentDetails {
            toxic_categories: self.toxic_categories,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ResponseDetectionDetailsToxicContentDetails> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ResponseDetectionDetailsToxicContentDetails::parse(value, mode)
    }
}
impl fmt::Debug for ResponseDetectionDetailsToxicContentDetailsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ResponseDetectionDetailsToxicContentDetailsBuilder([REDACTED])")
    }
}
impl fmt::Debug for ResponseDetectionDetailsToxicContentDetails {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ResponseDetectionDetailsToxicContentDetails([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012909`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ScanIdResult {
    #[serde(rename = "source", default)]
    pub source: Optional<String>,
    #[serde(rename = "req_id", default)]
    pub req_id: Optional<FiniteNumber>,
    #[serde(rename = "status", default)]
    pub status: Optional<String>,
    #[serde(rename = "scan_id", default)]
    pub scan_id: Optional<String>,
    #[serde(
        rename = "result",
        default,
        deserialize_with = "crate::data::empty_object_as_null"
    )]
    pub result: Patch<ScanResponse>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ScanIdResult {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["source", "req_id", "status", "scan_id", "result"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.source.is_unset() {
            map.serialize_entry("source", &self.source)?;
        }
        if !self.req_id.is_unset() {
            map.serialize_entry("req_id", &self.req_id)?;
        }
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        if !self.scan_id.is_unset() {
            map.serialize_entry("scan_id", &self.scan_id)?;
        }
        if !self.result.is_unset() {
            map.serialize_entry("result", &self.result)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ScanIdResult {
    pub fn builder() -> ScanIdResultBuilder {
        ScanIdResultBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_adopt2612_s012909";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ScanIdResultBuilder {
    source: Optional<String>,
    req_id: Optional<FiniteNumber>,
    status: Optional<String>,
    scan_id: Optional<String>,
    result: Patch<ScanResponse>,
    extensions: Extensions<JsonValue>,
}
impl ScanIdResultBuilder {
    pub fn source(mut self, value: Optional<String>) -> Self {
        self.source = value;
        self
    }
    pub fn req_id(mut self, value: Optional<FiniteNumber>) -> Self {
        self.req_id = value;
        self
    }
    pub fn status(mut self, value: Optional<String>) -> Self {
        self.status = value;
        self
    }
    pub fn scan_id(mut self, value: Optional<String>) -> Self {
        self.scan_id = value;
        self
    }
    pub fn result(mut self, value: Patch<ScanResponse>) -> Self {
        self.result = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ScanIdResult> {
        Ok(ScanIdResult {
            source: self.source,
            req_id: self.req_id,
            status: self.status,
            scan_id: self.scan_id,
            result: self.result,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ScanIdResult> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ScanIdResult::parse(value, mode)
    }
}
impl fmt::Debug for ScanIdResultBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanIdResultBuilder([REDACTED])")
    }
}
impl fmt::Debug for ScanIdResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanIdResult([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007748`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ScanRequest {
    #[serde(rename = "tr_id", default)]
    pub tr_id: Optional<String>,
    #[serde(rename = "session_id", default)]
    pub session_id: Optional<String>,
    #[serde(rename = "ai_profile")]
    pub ai_profile: AiProfile,
    #[serde(rename = "metadata", default)]
    pub metadata: Optional<Metadata>,
    #[serde(rename = "contents")]
    pub contents: Vec<ScanRequestContentsInner>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ScanRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["tr_id", "session_id", "ai_profile", "metadata", "contents"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.tr_id.is_unset() {
            map.serialize_entry("tr_id", &self.tr_id)?;
        }
        if !self.session_id.is_unset() {
            map.serialize_entry("session_id", &self.session_id)?;
        }
        map.serialize_entry("ai_profile", &self.ai_profile)?;
        if !self.metadata.is_unset() {
            map.serialize_entry("metadata", &self.metadata)?;
        }
        map.serialize_entry("contents", &self.contents)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ScanRequest {
    pub fn builder() -> ScanRequestBuilder {
        ScanRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007748";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ScanRequestBuilder {
    tr_id: Optional<String>,
    session_id: Optional<String>,
    ai_profile: Option<AiProfile>,
    metadata: Optional<Metadata>,
    contents: Option<Vec<ScanRequestContentsInner>>,
    extensions: Extensions<JsonValue>,
}
impl ScanRequestBuilder {
    pub fn tr_id(mut self, value: Optional<String>) -> Self {
        self.tr_id = value;
        self
    }
    pub fn session_id(mut self, value: Optional<String>) -> Self {
        self.session_id = value;
        self
    }
    pub fn ai_profile(mut self, value: AiProfile) -> Self {
        self.ai_profile = Some(value);
        self
    }
    pub fn metadata(mut self, value: Optional<Metadata>) -> Self {
        self.metadata = value;
        self
    }
    pub fn contents(mut self, value: Vec<ScanRequestContentsInner>) -> Self {
        self.contents = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ScanRequest> {
        Ok(ScanRequest {
            tr_id: self.tr_id,
            session_id: self.session_id,
            ai_profile: self
                .ai_profile
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            metadata: self.metadata,
            contents: self
                .contents
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ScanRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ScanRequest::parse(value, mode)
    }
}
impl fmt::Debug for ScanRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for ScanRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007775`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ScanRequestContentsInner {
    #[serde(rename = "prompt", default)]
    pub prompt: Optional<String>,
    #[serde(rename = "response", default)]
    pub response: Optional<String>,
    #[serde(rename = "code_prompt", default)]
    pub code_prompt: Optional<String>,
    #[serde(rename = "code_response", default)]
    pub code_response: Optional<String>,
    #[serde(rename = "context", default)]
    pub context: Optional<String>,
    #[serde(rename = "tool_event", default)]
    pub tool_event: Optional<ToolEvent>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ScanRequestContentsInner {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "prompt",
            "response",
            "code_prompt",
            "code_response",
            "context",
            "tool_event",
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
        if !self.prompt.is_unset() {
            map.serialize_entry("prompt", &self.prompt)?;
        }
        if !self.response.is_unset() {
            map.serialize_entry("response", &self.response)?;
        }
        if !self.code_prompt.is_unset() {
            map.serialize_entry("code_prompt", &self.code_prompt)?;
        }
        if !self.code_response.is_unset() {
            map.serialize_entry("code_response", &self.code_response)?;
        }
        if !self.context.is_unset() {
            map.serialize_entry("context", &self.context)?;
        }
        if !self.tool_event.is_unset() {
            map.serialize_entry("tool_event", &self.tool_event)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ScanRequestContentsInner {
    pub fn builder() -> ScanRequestContentsInnerBuilder {
        ScanRequestContentsInnerBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007775";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ScanRequestContentsInnerBuilder {
    prompt: Optional<String>,
    response: Optional<String>,
    code_prompt: Optional<String>,
    code_response: Optional<String>,
    context: Optional<String>,
    tool_event: Optional<ToolEvent>,
    extensions: Extensions<JsonValue>,
}
impl ScanRequestContentsInnerBuilder {
    pub fn prompt(mut self, value: Optional<String>) -> Self {
        self.prompt = value;
        self
    }
    pub fn response(mut self, value: Optional<String>) -> Self {
        self.response = value;
        self
    }
    pub fn code_prompt(mut self, value: Optional<String>) -> Self {
        self.code_prompt = value;
        self
    }
    pub fn code_response(mut self, value: Optional<String>) -> Self {
        self.code_response = value;
        self
    }
    pub fn context(mut self, value: Optional<String>) -> Self {
        self.context = value;
        self
    }
    pub fn tool_event(mut self, value: Optional<ToolEvent>) -> Self {
        self.tool_event = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ScanRequestContentsInner> {
        Ok(ScanRequestContentsInner {
            prompt: self.prompt,
            response: self.response,
            code_prompt: self.code_prompt,
            code_response: self.code_response,
            context: self.context,
            tool_event: self.tool_event,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ScanRequestContentsInner> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ScanRequestContentsInner::parse(value, mode)
    }
}
impl fmt::Debug for ScanRequestContentsInnerBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanRequestContentsInnerBuilder([REDACTED])")
    }
}
impl fmt::Debug for ScanRequestContentsInner {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanRequestContentsInner([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012920`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ScanResponse {
    #[serde(rename = "source", default)]
    pub source: Optional<String>,
    #[serde(rename = "report_id")]
    pub report_id: String,
    #[serde(rename = "scan_id")]
    pub scan_id: String,
    #[serde(rename = "tr_id", default)]
    pub tr_id: Optional<String>,
    #[serde(rename = "session_id", default)]
    pub session_id: Optional<String>,
    #[serde(rename = "profile_id", default)]
    pub profile_id: Optional<String>,
    #[serde(rename = "profile_name", default)]
    pub profile_name: Optional<String>,
    #[serde(rename = "category")]
    pub category: String,
    #[serde(rename = "action")]
    pub action: String,
    #[serde(rename = "timeout", default)]
    pub timeout: Optional<bool>,
    #[serde(rename = "error", default)]
    pub error: Optional<bool>,
    #[serde(rename = "errors", default)]
    pub errors: Optional<Vec<ContentError>>,
    #[serde(rename = "prompt_detected", default)]
    pub prompt_detected: Optional<PromptDetected>,
    #[serde(rename = "response_detected", default)]
    pub response_detected: Optional<ResponseDetected>,
    #[serde(rename = "prompt_masked_data", default)]
    pub prompt_masked_data: Optional<MaskedData>,
    #[serde(rename = "response_masked_data", default)]
    pub response_masked_data: Optional<MaskedData>,
    #[serde(rename = "prompt_detection_details", default)]
    pub prompt_detection_details: Optional<PromptDetectionDetails>,
    #[serde(rename = "response_detection_details", default)]
    pub response_detection_details: Optional<ResponseDetectionDetails>,
    #[serde(rename = "tool_detected", default)]
    pub tool_detected: Optional<ToolDetected>,
    #[serde(rename = "created_at", default)]
    pub created_at: Optional<String>,
    #[serde(rename = "completed_at", default)]
    pub completed_at: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ScanResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "source",
            "report_id",
            "scan_id",
            "tr_id",
            "session_id",
            "profile_id",
            "profile_name",
            "category",
            "action",
            "timeout",
            "error",
            "errors",
            "prompt_detected",
            "response_detected",
            "prompt_masked_data",
            "response_masked_data",
            "prompt_detection_details",
            "response_detection_details",
            "tool_detected",
            "created_at",
            "completed_at",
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
        if !self.source.is_unset() {
            map.serialize_entry("source", &self.source)?;
        }
        map.serialize_entry("report_id", &self.report_id)?;
        map.serialize_entry("scan_id", &self.scan_id)?;
        if !self.tr_id.is_unset() {
            map.serialize_entry("tr_id", &self.tr_id)?;
        }
        if !self.session_id.is_unset() {
            map.serialize_entry("session_id", &self.session_id)?;
        }
        if !self.profile_id.is_unset() {
            map.serialize_entry("profile_id", &self.profile_id)?;
        }
        if !self.profile_name.is_unset() {
            map.serialize_entry("profile_name", &self.profile_name)?;
        }
        map.serialize_entry("category", &self.category)?;
        map.serialize_entry("action", &self.action)?;
        if !self.timeout.is_unset() {
            map.serialize_entry("timeout", &self.timeout)?;
        }
        if !self.error.is_unset() {
            map.serialize_entry("error", &self.error)?;
        }
        if !self.errors.is_unset() {
            map.serialize_entry("errors", &self.errors)?;
        }
        if !self.prompt_detected.is_unset() {
            map.serialize_entry("prompt_detected", &self.prompt_detected)?;
        }
        if !self.response_detected.is_unset() {
            map.serialize_entry("response_detected", &self.response_detected)?;
        }
        if !self.prompt_masked_data.is_unset() {
            map.serialize_entry("prompt_masked_data", &self.prompt_masked_data)?;
        }
        if !self.response_masked_data.is_unset() {
            map.serialize_entry("response_masked_data", &self.response_masked_data)?;
        }
        if !self.prompt_detection_details.is_unset() {
            map.serialize_entry("prompt_detection_details", &self.prompt_detection_details)?;
        }
        if !self.response_detection_details.is_unset() {
            map.serialize_entry(
                "response_detection_details",
                &self.response_detection_details,
            )?;
        }
        if !self.tool_detected.is_unset() {
            map.serialize_entry("tool_detected", &self.tool_detected)?;
        }
        if !self.created_at.is_unset() {
            map.serialize_entry("created_at", &self.created_at)?;
        }
        if !self.completed_at.is_unset() {
            map.serialize_entry("completed_at", &self.completed_at)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ScanResponse {
    pub fn builder() -> ScanResponseBuilder {
        ScanResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_adopt2612_s012920";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ScanResponseBuilder {
    source: Optional<String>,
    report_id: Option<String>,
    scan_id: Option<String>,
    tr_id: Optional<String>,
    session_id: Optional<String>,
    profile_id: Optional<String>,
    profile_name: Optional<String>,
    category: Option<String>,
    action: Option<String>,
    timeout: Optional<bool>,
    error: Optional<bool>,
    errors: Optional<Vec<ContentError>>,
    prompt_detected: Optional<PromptDetected>,
    response_detected: Optional<ResponseDetected>,
    prompt_masked_data: Optional<MaskedData>,
    response_masked_data: Optional<MaskedData>,
    prompt_detection_details: Optional<PromptDetectionDetails>,
    response_detection_details: Optional<ResponseDetectionDetails>,
    tool_detected: Optional<ToolDetected>,
    created_at: Optional<String>,
    completed_at: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl ScanResponseBuilder {
    pub fn source(mut self, value: Optional<String>) -> Self {
        self.source = value;
        self
    }
    pub fn report_id(mut self, value: String) -> Self {
        self.report_id = Some(value);
        self
    }
    pub fn scan_id(mut self, value: String) -> Self {
        self.scan_id = Some(value);
        self
    }
    pub fn tr_id(mut self, value: Optional<String>) -> Self {
        self.tr_id = value;
        self
    }
    pub fn session_id(mut self, value: Optional<String>) -> Self {
        self.session_id = value;
        self
    }
    pub fn profile_id(mut self, value: Optional<String>) -> Self {
        self.profile_id = value;
        self
    }
    pub fn profile_name(mut self, value: Optional<String>) -> Self {
        self.profile_name = value;
        self
    }
    pub fn category(mut self, value: String) -> Self {
        self.category = Some(value);
        self
    }
    pub fn action(mut self, value: String) -> Self {
        self.action = Some(value);
        self
    }
    pub fn timeout(mut self, value: Optional<bool>) -> Self {
        self.timeout = value;
        self
    }
    pub fn error(mut self, value: Optional<bool>) -> Self {
        self.error = value;
        self
    }
    pub fn errors(mut self, value: Optional<Vec<ContentError>>) -> Self {
        self.errors = value;
        self
    }
    pub fn prompt_detected(mut self, value: Optional<PromptDetected>) -> Self {
        self.prompt_detected = value;
        self
    }
    pub fn response_detected(mut self, value: Optional<ResponseDetected>) -> Self {
        self.response_detected = value;
        self
    }
    pub fn prompt_masked_data(mut self, value: Optional<MaskedData>) -> Self {
        self.prompt_masked_data = value;
        self
    }
    pub fn response_masked_data(mut self, value: Optional<MaskedData>) -> Self {
        self.response_masked_data = value;
        self
    }
    pub fn prompt_detection_details(mut self, value: Optional<PromptDetectionDetails>) -> Self {
        self.prompt_detection_details = value;
        self
    }
    pub fn response_detection_details(mut self, value: Optional<ResponseDetectionDetails>) -> Self {
        self.response_detection_details = value;
        self
    }
    pub fn tool_detected(mut self, value: Optional<ToolDetected>) -> Self {
        self.tool_detected = value;
        self
    }
    pub fn created_at(mut self, value: Optional<String>) -> Self {
        self.created_at = value;
        self
    }
    pub fn completed_at(mut self, value: Optional<String>) -> Self {
        self.completed_at = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ScanResponse> {
        Ok(ScanResponse {
            source: self.source,
            report_id: self
                .report_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            scan_id: self
                .scan_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tr_id: self.tr_id,
            session_id: self.session_id,
            profile_id: self.profile_id,
            profile_name: self.profile_name,
            category: self
                .category
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            action: self
                .action
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            timeout: self.timeout,
            error: self.error,
            errors: self.errors,
            prompt_detected: self.prompt_detected,
            response_detected: self.response_detected,
            prompt_masked_data: self.prompt_masked_data,
            response_masked_data: self.response_masked_data,
            prompt_detection_details: self.prompt_detection_details,
            response_detection_details: self.response_detection_details,
            tool_detected: self.tool_detected,
            created_at: self.created_at,
            completed_at: self.completed_at,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ScanResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ScanResponse::parse(value, mode)
    }
}
impl fmt::Debug for ScanResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ScanResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012958`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ScanSummary {
    #[serde(rename = "detections")]
    pub detections: ToolDetectionFlags,
    #[serde(rename = "threats")]
    pub threats: Vec<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ScanSummary {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["detections", "threats"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("detections", &self.detections)?;
        map.serialize_entry("threats", &self.threats)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ScanSummary {
    pub fn builder() -> ScanSummaryBuilder {
        ScanSummaryBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012958";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ScanSummaryBuilder {
    detections: Option<ToolDetectionFlags>,
    threats: Option<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl ScanSummaryBuilder {
    pub fn detections(mut self, value: ToolDetectionFlags) -> Self {
        self.detections = Some(value);
        self
    }
    pub fn threats(mut self, value: Vec<String>) -> Self {
        self.threats = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ScanSummary> {
        Ok(ScanSummary {
            detections: self
                .detections
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            threats: self
                .threats
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ScanSummary> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ScanSummary::parse(value, mode)
    }
}
impl fmt::Debug for ScanSummaryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanSummaryBuilder([REDACTED])")
    }
}
impl fmt::Debug for ScanSummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanSummary([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007811`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TcReport {
    #[serde(rename = "toxic_categories", default)]
    pub toxic_categories: Optional<Vec<String>>,
    #[serde(rename = "confidence", default)]
    pub confidence: Optional<String>,
    #[serde(rename = "verdict", default)]
    pub verdict: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TcReport {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["toxic_categories", "confidence", "verdict"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.toxic_categories.is_unset() {
            map.serialize_entry("toxic_categories", &self.toxic_categories)?;
        }
        if !self.confidence.is_unset() {
            map.serialize_entry("confidence", &self.confidence)?;
        }
        if !self.verdict.is_unset() {
            map.serialize_entry("verdict", &self.verdict)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TcReport {
    pub fn builder() -> TcReportBuilder {
        TcReportBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007811";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TcReportBuilder {
    toxic_categories: Optional<Vec<String>>,
    confidence: Optional<String>,
    verdict: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl TcReportBuilder {
    pub fn toxic_categories(mut self, value: Optional<Vec<String>>) -> Self {
        self.toxic_categories = value;
        self
    }
    pub fn confidence(mut self, value: Optional<String>) -> Self {
        self.confidence = value;
        self
    }
    pub fn verdict(mut self, value: Optional<String>) -> Self {
        self.verdict = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TcReport> {
        Ok(TcReport {
            toxic_categories: self.toxic_categories,
            confidence: self.confidence,
            verdict: self.verdict,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<TcReport> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TcReport::parse(value, mode)
    }
}
impl fmt::Debug for TcReportBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TcReportBuilder([REDACTED])")
    }
}
impl fmt::Debug for TcReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TcReport([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007871`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TgReport {
    #[serde(rename = "allowed_topic_list", default)]
    pub allowed_topic_list: Optional<String>,
    #[serde(rename = "blocked_topic_list", default)]
    pub blocked_topic_list: Optional<String>,
    #[serde(rename = "allowedTopics", default)]
    pub allowed_topics: Optional<Vec<String>>,
    #[serde(rename = "blockedTopics", default)]
    pub blocked_topics: Optional<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TgReport {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "allowed_topic_list",
            "blocked_topic_list",
            "allowedTopics",
            "blockedTopics",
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
        if !self.allowed_topic_list.is_unset() {
            map.serialize_entry("allowed_topic_list", &self.allowed_topic_list)?;
        }
        if !self.blocked_topic_list.is_unset() {
            map.serialize_entry("blocked_topic_list", &self.blocked_topic_list)?;
        }
        if !self.allowed_topics.is_unset() {
            map.serialize_entry("allowedTopics", &self.allowed_topics)?;
        }
        if !self.blocked_topics.is_unset() {
            map.serialize_entry("blockedTopics", &self.blocked_topics)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TgReport {
    pub fn builder() -> TgReportBuilder {
        TgReportBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007871";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TgReportBuilder {
    allowed_topic_list: Optional<String>,
    blocked_topic_list: Optional<String>,
    allowed_topics: Optional<Vec<String>>,
    blocked_topics: Optional<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl TgReportBuilder {
    pub fn allowed_topic_list(mut self, value: Optional<String>) -> Self {
        self.allowed_topic_list = value;
        self
    }
    pub fn blocked_topic_list(mut self, value: Optional<String>) -> Self {
        self.blocked_topic_list = value;
        self
    }
    pub fn allowed_topics(mut self, value: Optional<Vec<String>>) -> Self {
        self.allowed_topics = value;
        self
    }
    pub fn blocked_topics(mut self, value: Optional<Vec<String>>) -> Self {
        self.blocked_topics = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TgReport> {
        Ok(TgReport {
            allowed_topic_list: self.allowed_topic_list,
            blocked_topic_list: self.blocked_topic_list,
            allowed_topics: self.allowed_topics,
            blocked_topics: self.blocked_topics,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<TgReport> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TgReport::parse(value, mode)
    }
}
impl fmt::Debug for TgReportBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TgReportBuilder([REDACTED])")
    }
}
impl fmt::Debug for TgReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TgReport([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s013003`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ThreatScanReport {
    #[serde(rename = "source", default)]
    pub source: Optional<String>,
    #[serde(rename = "report_id", default)]
    pub report_id: Optional<String>,
    #[serde(rename = "scan_id", default)]
    pub scan_id: Optional<String>,
    #[serde(rename = "req_id", default)]
    pub req_id: Optional<FiniteNumber>,
    #[serde(rename = "transaction_id", default)]
    pub transaction_id: Optional<String>,
    #[serde(rename = "session_id", default)]
    pub session_id: Optional<String>,
    #[serde(rename = "detection_results", default)]
    pub detection_results: Optional<Vec<DetectionServiceResult>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ThreatScanReport {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "source",
            "report_id",
            "scan_id",
            "req_id",
            "transaction_id",
            "session_id",
            "detection_results",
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
        if !self.source.is_unset() {
            map.serialize_entry("source", &self.source)?;
        }
        if !self.report_id.is_unset() {
            map.serialize_entry("report_id", &self.report_id)?;
        }
        if !self.scan_id.is_unset() {
            map.serialize_entry("scan_id", &self.scan_id)?;
        }
        if !self.req_id.is_unset() {
            map.serialize_entry("req_id", &self.req_id)?;
        }
        if !self.transaction_id.is_unset() {
            map.serialize_entry("transaction_id", &self.transaction_id)?;
        }
        if !self.session_id.is_unset() {
            map.serialize_entry("session_id", &self.session_id)?;
        }
        if !self.detection_results.is_unset() {
            map.serialize_entry("detection_results", &self.detection_results)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ThreatScanReport {
    pub fn builder() -> ThreatScanReportBuilder {
        ThreatScanReportBuilder::default()
    }
    pub const SCHEMA: &'static str = "s013003";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ThreatScanReportBuilder {
    source: Optional<String>,
    report_id: Optional<String>,
    scan_id: Optional<String>,
    req_id: Optional<FiniteNumber>,
    transaction_id: Optional<String>,
    session_id: Optional<String>,
    detection_results: Optional<Vec<DetectionServiceResult>>,
    extensions: Extensions<JsonValue>,
}
impl ThreatScanReportBuilder {
    pub fn source(mut self, value: Optional<String>) -> Self {
        self.source = value;
        self
    }
    pub fn report_id(mut self, value: Optional<String>) -> Self {
        self.report_id = value;
        self
    }
    pub fn scan_id(mut self, value: Optional<String>) -> Self {
        self.scan_id = value;
        self
    }
    pub fn req_id(mut self, value: Optional<FiniteNumber>) -> Self {
        self.req_id = value;
        self
    }
    pub fn transaction_id(mut self, value: Optional<String>) -> Self {
        self.transaction_id = value;
        self
    }
    pub fn session_id(mut self, value: Optional<String>) -> Self {
        self.session_id = value;
        self
    }
    pub fn detection_results(mut self, value: Optional<Vec<DetectionServiceResult>>) -> Self {
        self.detection_results = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ThreatScanReport> {
        Ok(ThreatScanReport {
            source: self.source,
            report_id: self.report_id,
            scan_id: self.scan_id,
            req_id: self.req_id,
            transaction_id: self.transaction_id,
            session_id: self.session_id,
            detection_results: self.detection_results,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ThreatScanReport> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ThreatScanReport::parse(value, mode)
    }
}
impl fmt::Debug for ThreatScanReportBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ThreatScanReportBuilder([REDACTED])")
    }
}
impl fmt::Debug for ThreatScanReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ThreatScanReport([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012952`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ToolDetected {
    #[serde(rename = "verdict", default)]
    pub verdict: Optional<String>,
    #[serde(rename = "metadata", default)]
    pub metadata: Optional<ToolEventMetadata>,
    #[serde(rename = "summary", default)]
    pub summary: Optional<ScanSummary>,
    #[serde(rename = "input_detected", default)]
    pub input_detected: Optional<IODetected>,
    #[serde(rename = "output_detected", default)]
    pub output_detected: Optional<IODetected>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ToolDetected {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "verdict",
            "metadata",
            "summary",
            "input_detected",
            "output_detected",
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
        if !self.verdict.is_unset() {
            map.serialize_entry("verdict", &self.verdict)?;
        }
        if !self.metadata.is_unset() {
            map.serialize_entry("metadata", &self.metadata)?;
        }
        if !self.summary.is_unset() {
            map.serialize_entry("summary", &self.summary)?;
        }
        if !self.input_detected.is_unset() {
            map.serialize_entry("input_detected", &self.input_detected)?;
        }
        if !self.output_detected.is_unset() {
            map.serialize_entry("output_detected", &self.output_detected)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ToolDetected {
    pub fn builder() -> ToolDetectedBuilder {
        ToolDetectedBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012952";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ToolDetectedBuilder {
    verdict: Optional<String>,
    metadata: Optional<ToolEventMetadata>,
    summary: Optional<ScanSummary>,
    input_detected: Optional<IODetected>,
    output_detected: Optional<IODetected>,
    extensions: Extensions<JsonValue>,
}
impl ToolDetectedBuilder {
    pub fn verdict(mut self, value: Optional<String>) -> Self {
        self.verdict = value;
        self
    }
    pub fn metadata(mut self, value: Optional<ToolEventMetadata>) -> Self {
        self.metadata = value;
        self
    }
    pub fn summary(mut self, value: Optional<ScanSummary>) -> Self {
        self.summary = value;
        self
    }
    pub fn input_detected(mut self, value: Optional<IODetected>) -> Self {
        self.input_detected = value;
        self
    }
    pub fn output_detected(mut self, value: Optional<IODetected>) -> Self {
        self.output_detected = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ToolDetected> {
        Ok(ToolDetected {
            verdict: self.verdict,
            metadata: self.metadata,
            summary: self.summary,
            input_detected: self.input_detected,
            output_detected: self.output_detected,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ToolDetected> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ToolDetected::parse(value, mode)
    }
}
impl fmt::Debug for ToolDetectedBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ToolDetectedBuilder([REDACTED])")
    }
}
impl fmt::Debug for ToolDetected {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ToolDetected([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012994`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ToolDetectionDetails {
    #[serde(rename = "topic_guardrails_details", default)]
    pub topic_guardrails_details: Optional<TopicGuardrailDetails>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ToolDetectionDetails {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["topic_guardrails_details"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.topic_guardrails_details.is_unset() {
            map.serialize_entry("topic_guardrails_details", &self.topic_guardrails_details)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ToolDetectionDetails {
    pub fn builder() -> ToolDetectionDetailsBuilder {
        ToolDetectionDetailsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012994";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ToolDetectionDetailsBuilder {
    topic_guardrails_details: Optional<TopicGuardrailDetails>,
    extensions: Extensions<JsonValue>,
}
impl ToolDetectionDetailsBuilder {
    pub fn topic_guardrails_details(mut self, value: Optional<TopicGuardrailDetails>) -> Self {
        self.topic_guardrails_details = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ToolDetectionDetails> {
        Ok(ToolDetectionDetails {
            topic_guardrails_details: self.topic_guardrails_details,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ToolDetectionDetails> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ToolDetectionDetails::parse(value, mode)
    }
}
impl fmt::Debug for ToolDetectionDetailsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ToolDetectionDetailsBuilder([REDACTED])")
    }
}
impl fmt::Debug for ToolDetectionDetails {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ToolDetectionDetails([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012985`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ToolDetectionEntry {
    #[serde(rename = "tool_invoked", default)]
    pub tool_invoked: Optional<String>,
    #[serde(rename = "detections", default)]
    pub detections: Optional<ToolDetectionFlags>,
    #[serde(rename = "threats", default)]
    pub threats: Optional<Vec<String>>,
    #[serde(rename = "details", default)]
    pub details: Optional<ToolDetectionDetails>,
    #[serde(rename = "masked_data", default)]
    pub masked_data: Optional<MaskedData>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ToolDetectionEntry {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "tool_invoked",
            "detections",
            "threats",
            "details",
            "masked_data",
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
        if !self.tool_invoked.is_unset() {
            map.serialize_entry("tool_invoked", &self.tool_invoked)?;
        }
        if !self.detections.is_unset() {
            map.serialize_entry("detections", &self.detections)?;
        }
        if !self.threats.is_unset() {
            map.serialize_entry("threats", &self.threats)?;
        }
        if !self.details.is_unset() {
            map.serialize_entry("details", &self.details)?;
        }
        if !self.masked_data.is_unset() {
            map.serialize_entry("masked_data", &self.masked_data)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ToolDetectionEntry {
    pub fn builder() -> ToolDetectionEntryBuilder {
        ToolDetectionEntryBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012985";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ToolDetectionEntryBuilder {
    tool_invoked: Optional<String>,
    detections: Optional<ToolDetectionFlags>,
    threats: Optional<Vec<String>>,
    details: Optional<ToolDetectionDetails>,
    masked_data: Optional<MaskedData>,
    extensions: Extensions<JsonValue>,
}
impl ToolDetectionEntryBuilder {
    pub fn tool_invoked(mut self, value: Optional<String>) -> Self {
        self.tool_invoked = value;
        self
    }
    pub fn detections(mut self, value: Optional<ToolDetectionFlags>) -> Self {
        self.detections = value;
        self
    }
    pub fn threats(mut self, value: Optional<Vec<String>>) -> Self {
        self.threats = value;
        self
    }
    pub fn details(mut self, value: Optional<ToolDetectionDetails>) -> Self {
        self.details = value;
        self
    }
    pub fn masked_data(mut self, value: Optional<MaskedData>) -> Self {
        self.masked_data = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ToolDetectionEntry> {
        Ok(ToolDetectionEntry {
            tool_invoked: self.tool_invoked,
            detections: self.detections,
            threats: self.threats,
            details: self.details,
            masked_data: self.masked_data,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ToolDetectionEntry> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ToolDetectionEntry::parse(value, mode)
    }
}
impl fmt::Debug for ToolDetectionEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ToolDetectionEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for ToolDetectionEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ToolDetectionEntry([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012960`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ToolDetectionFlags {
    #[serde(rename = "injection", default)]
    pub injection: Optional<bool>,
    #[serde(rename = "url_cats", default)]
    pub url_cats: Optional<bool>,
    #[serde(rename = "dlp", default)]
    pub dlp: Optional<bool>,
    #[serde(rename = "db_security", default)]
    pub db_security: Optional<bool>,
    #[serde(rename = "toxic_content", default)]
    pub toxic_content: Optional<bool>,
    #[serde(rename = "malicious_code", default)]
    pub malicious_code: Optional<bool>,
    #[serde(rename = "agent", default)]
    pub agent: Optional<bool>,
    #[serde(rename = "topic_violation", default)]
    pub topic_violation: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ToolDetectionFlags {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "injection",
            "url_cats",
            "dlp",
            "db_security",
            "toxic_content",
            "malicious_code",
            "agent",
            "topic_violation",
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
        if !self.injection.is_unset() {
            map.serialize_entry("injection", &self.injection)?;
        }
        if !self.url_cats.is_unset() {
            map.serialize_entry("url_cats", &self.url_cats)?;
        }
        if !self.dlp.is_unset() {
            map.serialize_entry("dlp", &self.dlp)?;
        }
        if !self.db_security.is_unset() {
            map.serialize_entry("db_security", &self.db_security)?;
        }
        if !self.toxic_content.is_unset() {
            map.serialize_entry("toxic_content", &self.toxic_content)?;
        }
        if !self.malicious_code.is_unset() {
            map.serialize_entry("malicious_code", &self.malicious_code)?;
        }
        if !self.agent.is_unset() {
            map.serialize_entry("agent", &self.agent)?;
        }
        if !self.topic_violation.is_unset() {
            map.serialize_entry("topic_violation", &self.topic_violation)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ToolDetectionFlags {
    pub fn builder() -> ToolDetectionFlagsBuilder {
        ToolDetectionFlagsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012960";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ToolDetectionFlagsBuilder {
    injection: Optional<bool>,
    url_cats: Optional<bool>,
    dlp: Optional<bool>,
    db_security: Optional<bool>,
    toxic_content: Optional<bool>,
    malicious_code: Optional<bool>,
    agent: Optional<bool>,
    topic_violation: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl ToolDetectionFlagsBuilder {
    pub fn injection(mut self, value: Optional<bool>) -> Self {
        self.injection = value;
        self
    }
    pub fn url_cats(mut self, value: Optional<bool>) -> Self {
        self.url_cats = value;
        self
    }
    pub fn dlp(mut self, value: Optional<bool>) -> Self {
        self.dlp = value;
        self
    }
    pub fn db_security(mut self, value: Optional<bool>) -> Self {
        self.db_security = value;
        self
    }
    pub fn toxic_content(mut self, value: Optional<bool>) -> Self {
        self.toxic_content = value;
        self
    }
    pub fn malicious_code(mut self, value: Optional<bool>) -> Self {
        self.malicious_code = value;
        self
    }
    pub fn agent(mut self, value: Optional<bool>) -> Self {
        self.agent = value;
        self
    }
    pub fn topic_violation(mut self, value: Optional<bool>) -> Self {
        self.topic_violation = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ToolDetectionFlags> {
        Ok(ToolDetectionFlags {
            injection: self.injection,
            url_cats: self.url_cats,
            dlp: self.dlp,
            db_security: self.db_security,
            toxic_content: self.toxic_content,
            malicious_code: self.malicious_code,
            agent: self.agent,
            topic_violation: self.topic_violation,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ToolDetectionFlags> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ToolDetectionFlags::parse(value, mode)
    }
}
impl fmt::Debug for ToolDetectionFlagsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ToolDetectionFlagsBuilder([REDACTED])")
    }
}
impl fmt::Debug for ToolDetectionFlags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ToolDetectionFlags([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007788`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ToolEvent {
    #[serde(rename = "metadata", default)]
    pub metadata: Optional<ToolEventMetadata>,
    #[serde(rename = "input", default)]
    pub input: Optional<String>,
    #[serde(rename = "output", default)]
    pub output: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ToolEvent {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["metadata", "input", "output"];
        if self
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
        if !self.input.is_unset() {
            map.serialize_entry("input", &self.input)?;
        }
        if !self.output.is_unset() {
            map.serialize_entry("output", &self.output)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ToolEvent {
    pub fn builder() -> ToolEventBuilder {
        ToolEventBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007788";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ToolEventBuilder {
    metadata: Optional<ToolEventMetadata>,
    input: Optional<String>,
    output: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl ToolEventBuilder {
    pub fn metadata(mut self, value: Optional<ToolEventMetadata>) -> Self {
        self.metadata = value;
        self
    }
    pub fn input(mut self, value: Optional<String>) -> Self {
        self.input = value;
        self
    }
    pub fn output(mut self, value: Optional<String>) -> Self {
        self.output = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ToolEvent> {
        Ok(ToolEvent {
            metadata: self.metadata,
            input: self.input,
            output: self.output,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ToolEvent> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ToolEvent::parse(value, mode)
    }
}
impl fmt::Debug for ToolEventBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ToolEventBuilder([REDACTED])")
    }
}
impl fmt::Debug for ToolEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ToolEvent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007792`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ToolEventMetadata {
    #[serde(rename = "ecosystem")]
    pub ecosystem: String,
    #[serde(rename = "method")]
    pub method: String,
    #[serde(rename = "server_name")]
    pub server_name: String,
    #[serde(rename = "tool_invoked", default)]
    pub tool_invoked: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ToolEventMetadata {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["ecosystem", "method", "server_name", "tool_invoked"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("ecosystem", &self.ecosystem)?;
        map.serialize_entry("method", &self.method)?;
        map.serialize_entry("server_name", &self.server_name)?;
        if !self.tool_invoked.is_unset() {
            map.serialize_entry("tool_invoked", &self.tool_invoked)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ToolEventMetadata {
    pub fn builder() -> ToolEventMetadataBuilder {
        ToolEventMetadataBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007792";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ToolEventMetadataBuilder {
    ecosystem: Option<String>,
    method: Option<String>,
    server_name: Option<String>,
    tool_invoked: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl ToolEventMetadataBuilder {
    pub fn ecosystem(mut self, value: String) -> Self {
        self.ecosystem = Some(value);
        self
    }
    pub fn method(mut self, value: String) -> Self {
        self.method = Some(value);
        self
    }
    pub fn server_name(mut self, value: String) -> Self {
        self.server_name = Some(value);
        self
    }
    pub fn tool_invoked(mut self, value: Optional<String>) -> Self {
        self.tool_invoked = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ToolEventMetadata> {
        Ok(ToolEventMetadata {
            ecosystem: self
                .ecosystem
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            method: self
                .method
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            server_name: self
                .server_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tool_invoked: self.tool_invoked,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ToolEventMetadata> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ToolEventMetadata::parse(value, mode)
    }
}
impl fmt::Debug for ToolEventMetadataBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ToolEventMetadataBuilder([REDACTED])")
    }
}
impl fmt::Debug for ToolEventMetadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ToolEventMetadata([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010316`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TopicGuardrailDetails {
    #[serde(rename = "allowed_topics", default)]
    pub allowed_topics: Optional<Vec<String>>,
    #[serde(rename = "blocked_topics", default)]
    pub blocked_topics: Optional<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TopicGuardrailDetails {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["allowed_topics", "blocked_topics"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.allowed_topics.is_unset() {
            map.serialize_entry("allowed_topics", &self.allowed_topics)?;
        }
        if !self.blocked_topics.is_unset() {
            map.serialize_entry("blocked_topics", &self.blocked_topics)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TopicGuardrailDetails {
    pub fn builder() -> TopicGuardrailDetailsBuilder {
        TopicGuardrailDetailsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010316";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TopicGuardrailDetailsBuilder {
    allowed_topics: Optional<Vec<String>>,
    blocked_topics: Optional<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl TopicGuardrailDetailsBuilder {
    pub fn allowed_topics(mut self, value: Optional<Vec<String>>) -> Self {
        self.allowed_topics = value;
        self
    }
    pub fn blocked_topics(mut self, value: Optional<Vec<String>>) -> Self {
        self.blocked_topics = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TopicGuardrailDetails> {
        Ok(TopicGuardrailDetails {
            allowed_topics: self.allowed_topics,
            blocked_topics: self.blocked_topics,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<TopicGuardrailDetails> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TopicGuardrailDetails::parse(value, mode)
    }
}
impl fmt::Debug for TopicGuardrailDetailsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TopicGuardrailDetailsBuilder([REDACTED])")
    }
}
impl fmt::Debug for TopicGuardrailDetails {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TopicGuardrailDetails([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007953`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct UrlfEntry {
    #[serde(rename = "url", default)]
    pub url: Optional<String>,
    #[serde(rename = "risk_level", default)]
    pub risk_level: Optional<String>,
    #[serde(rename = "action", default)]
    pub action: Optional<String>,
    #[serde(rename = "categories", default)]
    pub categories: Optional<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for UrlfEntry {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["url", "risk_level", "action", "categories"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.url.is_unset() {
            map.serialize_entry("url", &self.url)?;
        }
        if !self.risk_level.is_unset() {
            map.serialize_entry("risk_level", &self.risk_level)?;
        }
        if !self.action.is_unset() {
            map.serialize_entry("action", &self.action)?;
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
impl UrlfEntry {
    pub fn builder() -> UrlfEntryBuilder {
        UrlfEntryBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007953";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct UrlfEntryBuilder {
    url: Optional<String>,
    risk_level: Optional<String>,
    action: Optional<String>,
    categories: Optional<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl UrlfEntryBuilder {
    pub fn url(mut self, value: Optional<String>) -> Self {
        self.url = value;
        self
    }
    pub fn risk_level(mut self, value: Optional<String>) -> Self {
        self.risk_level = value;
        self
    }
    pub fn action(mut self, value: Optional<String>) -> Self {
        self.action = value;
        self
    }
    pub fn categories(mut self, value: Optional<Vec<String>>) -> Self {
        self.categories = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<UrlfEntry> {
        Ok(UrlfEntry {
            url: self.url,
            risk_level: self.risk_level,
            action: self.action,
            categories: self.categories,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<UrlfEntry> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        UrlfEntry::parse(value, mode)
    }
}
impl fmt::Debug for UrlfEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UrlfEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for UrlfEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UrlfEntry([REDACTED])")
    }
}

/// Capability-preserving alias of the canonical native model.
pub type ContentErrorTypeType = ContentErrorType;

/// Capability-preserving alias of the canonical native model.
pub type DetectionServiceNameType = DetectionServiceName;
