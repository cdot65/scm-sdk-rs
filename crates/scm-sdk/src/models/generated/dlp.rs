//! Generated native models. Regenerate with tools/generate_models.py.
#![allow(clippy::large_enum_variant)]
#![allow(unused_imports)]
use super::support::*;
use super::*;
use crate::data::{FiniteNumber, JsonObject, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract for frozen schema `s008540`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AdvancedDataProfileRequest {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "detection_rules")]
    pub detection_rules: Vec<DetectionRule>,
    #[serde(rename = "description", default)]
    pub description: Optional<String>,
    #[serde(rename = "is_granular_data_profile", default)]
    pub is_granular_data_profile: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AdvancedDataProfileRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "name",
            "detection_rules",
            "description",
            "is_granular_data_profile",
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
        map.serialize_entry("detection_rules", &self.detection_rules)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.is_granular_data_profile.is_unset() {
            map.serialize_entry("is_granular_data_profile", &self.is_granular_data_profile)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AdvancedDataProfileRequest {
    pub fn builder() -> AdvancedDataProfileRequestBuilder {
        AdvancedDataProfileRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008540";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AdvancedDataProfileRequestBuilder {
    name: Option<String>,
    detection_rules: Option<Vec<DetectionRule>>,
    description: Optional<String>,
    is_granular_data_profile: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl AdvancedDataProfileRequestBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn detection_rules(mut self, value: Vec<DetectionRule>) -> Self {
        self.detection_rules = Some(value);
        self
    }
    pub fn description(mut self, value: Optional<String>) -> Self {
        self.description = value;
        self
    }
    pub fn is_granular_data_profile(mut self, value: Optional<bool>) -> Self {
        self.is_granular_data_profile = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AdvancedDataProfileRequest> {
        Ok(AdvancedDataProfileRequest {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            detection_rules: self
                .detection_rules
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            is_granular_data_profile: self.is_granular_data_profile,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AdvancedDataProfileRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AdvancedDataProfileRequest::parse(value, mode)
    }
}
impl fmt::Debug for AdvancedDataProfileRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AdvancedDataProfileRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for AdvancedDataProfileRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AdvancedDataProfileRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008040`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AppExclusion {
    #[serde(rename = "app_id", default)]
    pub app_id: Patch<String>,
    #[serde(rename = "app_name", default)]
    pub app_name: Patch<String>,
    #[serde(rename = "type", default)]
    pub r#type: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AppExclusion {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["app_id", "app_name", "type"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.app_id.is_unset() {
            map.serialize_entry("app_id", &self.app_id)?;
        }
        if !self.app_name.is_unset() {
            map.serialize_entry("app_name", &self.app_name)?;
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
impl AppExclusion {
    pub fn builder() -> AppExclusionBuilder {
        AppExclusionBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008040";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AppExclusionBuilder {
    app_id: Patch<String>,
    app_name: Patch<String>,
    r#type: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl AppExclusionBuilder {
    pub fn app_id(mut self, value: Patch<String>) -> Self {
        self.app_id = value;
        self
    }
    pub fn app_name(mut self, value: Patch<String>) -> Self {
        self.app_name = value;
        self
    }
    pub fn r#type(mut self, value: Patch<String>) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AppExclusion> {
        Ok(AppExclusion {
            app_id: self.app_id,
            app_name: self.app_name,
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<AppExclusion> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AppExclusion::parse(value, mode)
    }
}
impl fmt::Debug for AppExclusionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AppExclusionBuilder([REDACTED])")
    }
}
impl fmt::Debug for AppExclusion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AppExclusion([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008022`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AuditResponse {
    #[serde(rename = "created_at", default)]
    pub created_at: Patch<AuditResponseCreatedAt>,
    #[serde(rename = "created_by", default)]
    pub created_by: Patch<String>,
    #[serde(rename = "updated_at", default)]
    pub updated_at: Patch<AuditResponseUpdatedAt>,
    #[serde(rename = "updated_by", default)]
    pub updated_by: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AuditResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["created_at", "created_by", "updated_at", "updated_by"];
        if self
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
        if !self.updated_at.is_unset() {
            map.serialize_entry("updated_at", &self.updated_at)?;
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
impl AuditResponse {
    pub fn builder() -> AuditResponseBuilder {
        AuditResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008022";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AuditResponseBuilder {
    created_at: Patch<AuditResponseCreatedAt>,
    created_by: Patch<String>,
    updated_at: Patch<AuditResponseUpdatedAt>,
    updated_by: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl AuditResponseBuilder {
    pub fn created_at(mut self, value: Patch<AuditResponseCreatedAt>) -> Self {
        self.created_at = value;
        self
    }
    pub fn created_by(mut self, value: Patch<String>) -> Self {
        self.created_by = value;
        self
    }
    pub fn updated_at(mut self, value: Patch<AuditResponseUpdatedAt>) -> Self {
        self.updated_at = value;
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
    pub fn build(self) -> crate::Result<AuditResponse> {
        Ok(AuditResponse {
            created_at: self.created_at,
            created_by: self.created_by,
            updated_at: self.updated_at,
            updated_by: self.updated_by,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<AuditResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AuditResponse::parse(value, mode)
    }
}
impl fmt::Debug for AuditResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuditResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for AuditResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuditResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008026`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum AuditResponseCreatedAt {
    Variant1(String),
    Variant2(AuditResponseCreatedAtVariant2),
    Unknown(JsonValue),
}
impl fmt::Debug for AuditResponseCreatedAt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuditResponseCreatedAt([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008028`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize)]
#[serde(transparent)]
pub struct AuditResponseCreatedAtVariant2(FiniteNumber);
impl AuditResponseCreatedAtVariant2 {
    pub fn new(value: FiniteNumber) -> crate::Result<Self> {
        crate::validation::parse(
            "s008028",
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
impl<'de> Deserialize<'de> for AuditResponseCreatedAtVariant2 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = FiniteNumber::deserialize(d)?;
        Self::new(value).map_err(|_| serde::de::Error::custom("number contract mismatch"))
    }
}
impl fmt::Debug for AuditResponseCreatedAtVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuditResponseCreatedAtVariant2([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008034`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum AuditResponseUpdatedAt {
    Variant1(String),
    Variant2(AuditResponseUpdatedAtVariant2),
    Unknown(JsonValue),
}
impl fmt::Debug for AuditResponseUpdatedAt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuditResponseUpdatedAt([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008036`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize)]
#[serde(transparent)]
pub struct AuditResponseUpdatedAtVariant2(FiniteNumber);
impl AuditResponseUpdatedAtVariant2 {
    pub fn new(value: FiniteNumber) -> crate::Result<Self> {
        crate::validation::parse(
            "s008036",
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
impl<'de> Deserialize<'de> for AuditResponseUpdatedAtVariant2 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = FiniteNumber::deserialize(d)?;
        Self::new(value).map_err(|_| serde::de::Error::custom("number contract mismatch"))
    }
}
impl fmt::Debug for AuditResponseUpdatedAtVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuditResponseUpdatedAtVariant2([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008310`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ComparisonOperatorType {
    LessThan,
    LessThanOrEqualTo,
    GreaterThanOrEqualTo,
    GreaterThan,
    EqualTo,
    Unknown(String),
}
impl ComparisonOperatorType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::LessThan => "less_than",
            Self::LessThanOrEqualTo => "less_than_or_equal_to",
            Self::GreaterThanOrEqualTo => "greater_than_or_equal_to",
            Self::GreaterThan => "greater_than",
            Self::EqualTo => "equal_to",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for ComparisonOperatorType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ComparisonOperatorType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "less_than" => Self::LessThan,
            "less_than_or_equal_to" => Self::LessThanOrEqualTo,
            "greater_than_or_equal_to" => Self::GreaterThanOrEqualTo,
            "greater_than" => Self::GreaterThan,
            "equal_to" => Self::EqualTo,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ComparisonOperatorType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ComparisonOperatorType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008132`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DataFilteringDetails {
    #[serde(rename = "action", default)]
    pub action: Patch<String>,
    #[serde(rename = "dataProfileId", default)]
    pub data_profile_id: Patch<FiniteNumber>,
    #[serde(rename = "direction", default)]
    pub direction: Patch<String>,
    #[serde(rename = "euc_template_id", default)]
    pub euc_template_id: Patch<String>,
    #[serde(rename = "fileBased", default)]
    pub file_based: Patch<String>,
    #[serde(rename = "fileTypes", default)]
    pub file_types: Patch<Vec<String>>,
    #[serde(rename = "is_end_user_coaching_enabled", default)]
    pub is_end_user_coaching_enabled: Patch<bool>,
    #[serde(rename = "logSeverity", default)]
    pub log_severity: Patch<String>,
    #[serde(rename = "nonFileBased", default)]
    pub non_file_based: Patch<String>,
    #[serde(rename = "scanType", default)]
    pub scan_type: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DataFilteringDetails {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "action",
            "dataProfileId",
            "direction",
            "euc_template_id",
            "fileBased",
            "fileTypes",
            "is_end_user_coaching_enabled",
            "logSeverity",
            "nonFileBased",
            "scanType",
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
        if !self.data_profile_id.is_unset() {
            map.serialize_entry("dataProfileId", &self.data_profile_id)?;
        }
        if !self.direction.is_unset() {
            map.serialize_entry("direction", &self.direction)?;
        }
        if !self.euc_template_id.is_unset() {
            map.serialize_entry("euc_template_id", &self.euc_template_id)?;
        }
        if !self.file_based.is_unset() {
            map.serialize_entry("fileBased", &self.file_based)?;
        }
        if !self.file_types.is_unset() {
            map.serialize_entry("fileTypes", &self.file_types)?;
        }
        if !self.is_end_user_coaching_enabled.is_unset() {
            map.serialize_entry(
                "is_end_user_coaching_enabled",
                &self.is_end_user_coaching_enabled,
            )?;
        }
        if !self.log_severity.is_unset() {
            map.serialize_entry("logSeverity", &self.log_severity)?;
        }
        if !self.non_file_based.is_unset() {
            map.serialize_entry("nonFileBased", &self.non_file_based)?;
        }
        if !self.scan_type.is_unset() {
            map.serialize_entry("scanType", &self.scan_type)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DataFilteringDetails {
    pub fn builder() -> DataFilteringDetailsBuilder {
        DataFilteringDetailsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008132";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DataFilteringDetailsBuilder {
    action: Patch<String>,
    data_profile_id: Patch<FiniteNumber>,
    direction: Patch<String>,
    euc_template_id: Patch<String>,
    file_based: Patch<String>,
    file_types: Patch<Vec<String>>,
    is_end_user_coaching_enabled: Patch<bool>,
    log_severity: Patch<String>,
    non_file_based: Patch<String>,
    scan_type: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl DataFilteringDetailsBuilder {
    pub fn action(mut self, value: Patch<String>) -> Self {
        self.action = value;
        self
    }
    pub fn data_profile_id(mut self, value: Patch<FiniteNumber>) -> Self {
        self.data_profile_id = value;
        self
    }
    pub fn direction(mut self, value: Patch<String>) -> Self {
        self.direction = value;
        self
    }
    pub fn euc_template_id(mut self, value: Patch<String>) -> Self {
        self.euc_template_id = value;
        self
    }
    pub fn file_based(mut self, value: Patch<String>) -> Self {
        self.file_based = value;
        self
    }
    pub fn file_types(mut self, value: Patch<Vec<String>>) -> Self {
        self.file_types = value;
        self
    }
    pub fn is_end_user_coaching_enabled(mut self, value: Patch<bool>) -> Self {
        self.is_end_user_coaching_enabled = value;
        self
    }
    pub fn log_severity(mut self, value: Patch<String>) -> Self {
        self.log_severity = value;
        self
    }
    pub fn non_file_based(mut self, value: Patch<String>) -> Self {
        self.non_file_based = value;
        self
    }
    pub fn scan_type(mut self, value: Patch<String>) -> Self {
        self.scan_type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DataFilteringDetails> {
        Ok(DataFilteringDetails {
            action: self.action,
            data_profile_id: self.data_profile_id,
            direction: self.direction,
            euc_template_id: self.euc_template_id,
            file_based: self.file_based,
            file_types: self.file_types,
            is_end_user_coaching_enabled: self.is_end_user_coaching_enabled,
            log_severity: self.log_severity,
            non_file_based: self.non_file_based,
            scan_type: self.scan_type,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DataFilteringDetails> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DataFilteringDetails::parse(value, mode)
    }
}
impl fmt::Debug for DataFilteringDetailsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataFilteringDetailsBuilder([REDACTED])")
    }
}
impl fmt::Debug for DataFilteringDetails {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataFilteringDetails([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008165`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DataFilteringProfileRequest {
    #[serde(rename = "file_based")]
    pub file_based: bool,
    #[serde(rename = "non_file_based")]
    pub non_file_based: bool,
    #[serde(rename = "description", default)]
    pub description: Optional<String>,
    #[serde(rename = "direction", default)]
    pub direction: Optional<DataFilteringProfileRequestDirection>,
    #[serde(rename = "log_severity", default)]
    pub log_severity: Optional<DataFilteringProfileRequestLogSeverity>,
    #[serde(rename = "scan_type", default)]
    pub scan_type: Optional<DataFilteringProfileRequestScanType>,
    #[serde(rename = "data_profile_id", default)]
    pub data_profile_id: Optional<FiniteNumber>,
    #[serde(rename = "euc_template_id", default)]
    pub euc_template_id: Optional<String>,
    #[serde(rename = "is_end_user_coaching_enabled", default)]
    pub is_end_user_coaching_enabled: Optional<bool>,
    #[serde(rename = "is_granular_profile", default)]
    pub is_granular_profile: Optional<bool>,
    #[serde(rename = "file_type", default)]
    pub file_type: Optional<Vec<String>>,
    #[serde(rename = "criteria_details", default)]
    pub criteria_details: Optional<Vec<DataFilteringDetails>>,
    #[serde(rename = "exception_rules", default)]
    pub exception_rules: Optional<Vec<ExceptionRuleDTO>>,
    #[serde(rename = "exclusions", default)]
    pub exclusions: Optional<Exclusions>,
    #[serde(rename = "rule1", default)]
    pub rule1: Optional<DataFilteringRuleDTO>,
    #[serde(rename = "rule2", default)]
    pub rule2: Optional<DataFilteringRuleDTO>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DataFilteringProfileRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "file_based",
            "non_file_based",
            "description",
            "direction",
            "log_severity",
            "scan_type",
            "data_profile_id",
            "euc_template_id",
            "is_end_user_coaching_enabled",
            "is_granular_profile",
            "file_type",
            "criteria_details",
            "exception_rules",
            "exclusions",
            "rule1",
            "rule2",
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
        map.serialize_entry("file_based", &self.file_based)?;
        map.serialize_entry("non_file_based", &self.non_file_based)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.direction.is_unset() {
            map.serialize_entry("direction", &self.direction)?;
        }
        if !self.log_severity.is_unset() {
            map.serialize_entry("log_severity", &self.log_severity)?;
        }
        if !self.scan_type.is_unset() {
            map.serialize_entry("scan_type", &self.scan_type)?;
        }
        if !self.data_profile_id.is_unset() {
            map.serialize_entry("data_profile_id", &self.data_profile_id)?;
        }
        if !self.euc_template_id.is_unset() {
            map.serialize_entry("euc_template_id", &self.euc_template_id)?;
        }
        if !self.is_end_user_coaching_enabled.is_unset() {
            map.serialize_entry(
                "is_end_user_coaching_enabled",
                &self.is_end_user_coaching_enabled,
            )?;
        }
        if !self.is_granular_profile.is_unset() {
            map.serialize_entry("is_granular_profile", &self.is_granular_profile)?;
        }
        if !self.file_type.is_unset() {
            map.serialize_entry("file_type", &self.file_type)?;
        }
        if !self.criteria_details.is_unset() {
            map.serialize_entry("criteria_details", &self.criteria_details)?;
        }
        if !self.exception_rules.is_unset() {
            map.serialize_entry("exception_rules", &self.exception_rules)?;
        }
        if !self.exclusions.is_unset() {
            map.serialize_entry("exclusions", &self.exclusions)?;
        }
        if !self.rule1.is_unset() {
            map.serialize_entry("rule1", &self.rule1)?;
        }
        if !self.rule2.is_unset() {
            map.serialize_entry("rule2", &self.rule2)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DataFilteringProfileRequest {
    pub fn builder() -> DataFilteringProfileRequestBuilder {
        DataFilteringProfileRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008165";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DataFilteringProfileRequestBuilder {
    file_based: Option<bool>,
    non_file_based: Option<bool>,
    description: Optional<String>,
    direction: Optional<DataFilteringProfileRequestDirection>,
    log_severity: Optional<DataFilteringProfileRequestLogSeverity>,
    scan_type: Optional<DataFilteringProfileRequestScanType>,
    data_profile_id: Optional<FiniteNumber>,
    euc_template_id: Optional<String>,
    is_end_user_coaching_enabled: Optional<bool>,
    is_granular_profile: Optional<bool>,
    file_type: Optional<Vec<String>>,
    criteria_details: Optional<Vec<DataFilteringDetails>>,
    exception_rules: Optional<Vec<ExceptionRuleDTO>>,
    exclusions: Optional<Exclusions>,
    rule1: Optional<DataFilteringRuleDTO>,
    rule2: Optional<DataFilteringRuleDTO>,
    extensions: Extensions<JsonValue>,
}
impl DataFilteringProfileRequestBuilder {
    pub fn file_based(mut self, value: bool) -> Self {
        self.file_based = Some(value);
        self
    }
    pub fn non_file_based(mut self, value: bool) -> Self {
        self.non_file_based = Some(value);
        self
    }
    pub fn description(mut self, value: Optional<String>) -> Self {
        self.description = value;
        self
    }
    pub fn direction(mut self, value: Optional<DataFilteringProfileRequestDirection>) -> Self {
        self.direction = value;
        self
    }
    pub fn log_severity(mut self, value: Optional<DataFilteringProfileRequestLogSeverity>) -> Self {
        self.log_severity = value;
        self
    }
    pub fn scan_type(mut self, value: Optional<DataFilteringProfileRequestScanType>) -> Self {
        self.scan_type = value;
        self
    }
    pub fn data_profile_id(mut self, value: Optional<FiniteNumber>) -> Self {
        self.data_profile_id = value;
        self
    }
    pub fn euc_template_id(mut self, value: Optional<String>) -> Self {
        self.euc_template_id = value;
        self
    }
    pub fn is_end_user_coaching_enabled(mut self, value: Optional<bool>) -> Self {
        self.is_end_user_coaching_enabled = value;
        self
    }
    pub fn is_granular_profile(mut self, value: Optional<bool>) -> Self {
        self.is_granular_profile = value;
        self
    }
    pub fn file_type(mut self, value: Optional<Vec<String>>) -> Self {
        self.file_type = value;
        self
    }
    pub fn criteria_details(mut self, value: Optional<Vec<DataFilteringDetails>>) -> Self {
        self.criteria_details = value;
        self
    }
    pub fn exception_rules(mut self, value: Optional<Vec<ExceptionRuleDTO>>) -> Self {
        self.exception_rules = value;
        self
    }
    pub fn exclusions(mut self, value: Optional<Exclusions>) -> Self {
        self.exclusions = value;
        self
    }
    pub fn rule1(mut self, value: Optional<DataFilteringRuleDTO>) -> Self {
        self.rule1 = value;
        self
    }
    pub fn rule2(mut self, value: Optional<DataFilteringRuleDTO>) -> Self {
        self.rule2 = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DataFilteringProfileRequest> {
        Ok(DataFilteringProfileRequest {
            file_based: self
                .file_based
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            non_file_based: self
                .non_file_based
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            direction: self.direction,
            log_severity: self.log_severity,
            scan_type: self.scan_type,
            data_profile_id: self.data_profile_id,
            euc_template_id: self.euc_template_id,
            is_end_user_coaching_enabled: self.is_end_user_coaching_enabled,
            is_granular_profile: self.is_granular_profile,
            file_type: self.file_type,
            criteria_details: self.criteria_details,
            exception_rules: self.exception_rules,
            exclusions: self.exclusions,
            rule1: self.rule1,
            rule2: self.rule2,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DataFilteringProfileRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DataFilteringProfileRequest::parse(value, mode)
    }
}
impl fmt::Debug for DataFilteringProfileRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataFilteringProfileRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for DataFilteringProfileRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataFilteringProfileRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008172`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DataFilteringProfileRequestDirection {
    BOTH,
    UPLOAD,
    DOWNLOAD,
    Unknown(String),
}
impl DataFilteringProfileRequestDirection {
    pub fn as_str(&self) -> &str {
        match self {
            Self::BOTH => "BOTH",
            Self::UPLOAD => "UPLOAD",
            Self::DOWNLOAD => "DOWNLOAD",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for DataFilteringProfileRequestDirection {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DataFilteringProfileRequestDirection {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "BOTH" => Self::BOTH,
            "UPLOAD" => Self::UPLOAD,
            "DOWNLOAD" => Self::DOWNLOAD,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for DataFilteringProfileRequestDirection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataFilteringProfileRequestDirection([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008174`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DataFilteringProfileRequestLogSeverity {
    CRITICAL,
    HIGH,
    MEDIUM,
    LOW,
    INFORMATIONAL,
    Unknown(String),
}
impl DataFilteringProfileRequestLogSeverity {
    pub fn as_str(&self) -> &str {
        match self {
            Self::CRITICAL => "CRITICAL",
            Self::HIGH => "HIGH",
            Self::MEDIUM => "MEDIUM",
            Self::LOW => "LOW",
            Self::INFORMATIONAL => "INFORMATIONAL",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for DataFilteringProfileRequestLogSeverity {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DataFilteringProfileRequestLogSeverity {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "CRITICAL" => Self::CRITICAL,
            "HIGH" => Self::HIGH,
            "MEDIUM" => Self::MEDIUM,
            "LOW" => Self::LOW,
            "INFORMATIONAL" => Self::INFORMATIONAL,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for DataFilteringProfileRequestLogSeverity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataFilteringProfileRequestLogSeverity([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008176`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DataFilteringProfileRequestScanType {
    Include,
    Exclude,
    Unknown(String),
}
impl DataFilteringProfileRequestScanType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Include => "include",
            Self::Exclude => "exclude",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for DataFilteringProfileRequestScanType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DataFilteringProfileRequestScanType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "include" => Self::Include,
            "exclude" => Self::Exclude,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for DataFilteringProfileRequestScanType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataFilteringProfileRequestScanType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008195`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DataFilteringProfileResponse {
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "tenant_id", default)]
    pub tenant_id: Patch<String>,
    #[serde(rename = "type", default)]
    pub r#type: Patch<String>,
    #[serde(rename = "data_profile_id", default)]
    pub data_profile_id: Patch<FiniteNumber>,
    #[serde(rename = "direction", default)]
    pub direction: Patch<String>,
    #[serde(rename = "file_based", default)]
    pub file_based: Patch<bool>,
    #[serde(rename = "non_file_based", default)]
    pub non_file_based: Patch<bool>,
    #[serde(rename = "log_severity", default)]
    pub log_severity: Patch<String>,
    #[serde(rename = "scan_type", default)]
    pub scan_type: Patch<DataFilteringProfileResponseScanType>,
    #[serde(rename = "is_end_user_coaching_enabled", default)]
    pub is_end_user_coaching_enabled: Patch<bool>,
    #[serde(rename = "is_granular_profile", default)]
    pub is_granular_profile: Patch<bool>,
    #[serde(rename = "is_parent_managed", default)]
    pub is_parent_managed: Patch<bool>,
    #[serde(rename = "euc_template_id", default)]
    pub euc_template_id: Patch<String>,
    #[serde(rename = "version", default)]
    pub version: Patch<FiniteNumber>,
    #[serde(rename = "file_type", default)]
    pub file_type: Patch<Vec<String>>,
    #[serde(rename = "audit_metadata", default)]
    pub audit_metadata: Patch<AuditResponse>,
    #[serde(rename = "criteria_details", default)]
    pub criteria_details: Patch<Vec<DataFilteringDetails>>,
    #[serde(rename = "exception_rules", default)]
    pub exception_rules: Patch<Vec<ExceptionRuleDTO>>,
    #[serde(rename = "exclusions", default)]
    pub exclusions: Patch<Exclusions>,
    #[serde(rename = "rule1", default)]
    pub rule1: Patch<DataFilteringRuleDTO>,
    #[serde(rename = "rule2", default)]
    pub rule2: Patch<DataFilteringRuleDTO>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DataFilteringProfileResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "name",
            "description",
            "tenant_id",
            "type",
            "data_profile_id",
            "direction",
            "file_based",
            "non_file_based",
            "log_severity",
            "scan_type",
            "is_end_user_coaching_enabled",
            "is_granular_profile",
            "is_parent_managed",
            "euc_template_id",
            "version",
            "file_type",
            "audit_metadata",
            "criteria_details",
            "exception_rules",
            "exclusions",
            "rule1",
            "rule2",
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
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.tenant_id.is_unset() {
            map.serialize_entry("tenant_id", &self.tenant_id)?;
        }
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        if !self.data_profile_id.is_unset() {
            map.serialize_entry("data_profile_id", &self.data_profile_id)?;
        }
        if !self.direction.is_unset() {
            map.serialize_entry("direction", &self.direction)?;
        }
        if !self.file_based.is_unset() {
            map.serialize_entry("file_based", &self.file_based)?;
        }
        if !self.non_file_based.is_unset() {
            map.serialize_entry("non_file_based", &self.non_file_based)?;
        }
        if !self.log_severity.is_unset() {
            map.serialize_entry("log_severity", &self.log_severity)?;
        }
        if !self.scan_type.is_unset() {
            map.serialize_entry("scan_type", &self.scan_type)?;
        }
        if !self.is_end_user_coaching_enabled.is_unset() {
            map.serialize_entry(
                "is_end_user_coaching_enabled",
                &self.is_end_user_coaching_enabled,
            )?;
        }
        if !self.is_granular_profile.is_unset() {
            map.serialize_entry("is_granular_profile", &self.is_granular_profile)?;
        }
        if !self.is_parent_managed.is_unset() {
            map.serialize_entry("is_parent_managed", &self.is_parent_managed)?;
        }
        if !self.euc_template_id.is_unset() {
            map.serialize_entry("euc_template_id", &self.euc_template_id)?;
        }
        if !self.version.is_unset() {
            map.serialize_entry("version", &self.version)?;
        }
        if !self.file_type.is_unset() {
            map.serialize_entry("file_type", &self.file_type)?;
        }
        if !self.audit_metadata.is_unset() {
            map.serialize_entry("audit_metadata", &self.audit_metadata)?;
        }
        if !self.criteria_details.is_unset() {
            map.serialize_entry("criteria_details", &self.criteria_details)?;
        }
        if !self.exception_rules.is_unset() {
            map.serialize_entry("exception_rules", &self.exception_rules)?;
        }
        if !self.exclusions.is_unset() {
            map.serialize_entry("exclusions", &self.exclusions)?;
        }
        if !self.rule1.is_unset() {
            map.serialize_entry("rule1", &self.rule1)?;
        }
        if !self.rule2.is_unset() {
            map.serialize_entry("rule2", &self.rule2)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DataFilteringProfileResponse {
    pub fn builder() -> DataFilteringProfileResponseBuilder {
        DataFilteringProfileResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008195";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DataFilteringProfileResponseBuilder {
    id: Patch<String>,
    name: Patch<String>,
    description: Patch<String>,
    tenant_id: Patch<String>,
    r#type: Patch<String>,
    data_profile_id: Patch<FiniteNumber>,
    direction: Patch<String>,
    file_based: Patch<bool>,
    non_file_based: Patch<bool>,
    log_severity: Patch<String>,
    scan_type: Patch<DataFilteringProfileResponseScanType>,
    is_end_user_coaching_enabled: Patch<bool>,
    is_granular_profile: Patch<bool>,
    is_parent_managed: Patch<bool>,
    euc_template_id: Patch<String>,
    version: Patch<FiniteNumber>,
    file_type: Patch<Vec<String>>,
    audit_metadata: Patch<AuditResponse>,
    criteria_details: Patch<Vec<DataFilteringDetails>>,
    exception_rules: Patch<Vec<ExceptionRuleDTO>>,
    exclusions: Patch<Exclusions>,
    rule1: Patch<DataFilteringRuleDTO>,
    rule2: Patch<DataFilteringRuleDTO>,
    extensions: Extensions<JsonValue>,
}
impl DataFilteringProfileResponseBuilder {
    pub fn id(mut self, value: Patch<String>) -> Self {
        self.id = value;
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
    pub fn tenant_id(mut self, value: Patch<String>) -> Self {
        self.tenant_id = value;
        self
    }
    pub fn r#type(mut self, value: Patch<String>) -> Self {
        self.r#type = value;
        self
    }
    pub fn data_profile_id(mut self, value: Patch<FiniteNumber>) -> Self {
        self.data_profile_id = value;
        self
    }
    pub fn direction(mut self, value: Patch<String>) -> Self {
        self.direction = value;
        self
    }
    pub fn file_based(mut self, value: Patch<bool>) -> Self {
        self.file_based = value;
        self
    }
    pub fn non_file_based(mut self, value: Patch<bool>) -> Self {
        self.non_file_based = value;
        self
    }
    pub fn log_severity(mut self, value: Patch<String>) -> Self {
        self.log_severity = value;
        self
    }
    pub fn scan_type(mut self, value: Patch<DataFilteringProfileResponseScanType>) -> Self {
        self.scan_type = value;
        self
    }
    pub fn is_end_user_coaching_enabled(mut self, value: Patch<bool>) -> Self {
        self.is_end_user_coaching_enabled = value;
        self
    }
    pub fn is_granular_profile(mut self, value: Patch<bool>) -> Self {
        self.is_granular_profile = value;
        self
    }
    pub fn is_parent_managed(mut self, value: Patch<bool>) -> Self {
        self.is_parent_managed = value;
        self
    }
    pub fn euc_template_id(mut self, value: Patch<String>) -> Self {
        self.euc_template_id = value;
        self
    }
    pub fn version(mut self, value: Patch<FiniteNumber>) -> Self {
        self.version = value;
        self
    }
    pub fn file_type(mut self, value: Patch<Vec<String>>) -> Self {
        self.file_type = value;
        self
    }
    pub fn audit_metadata(mut self, value: Patch<AuditResponse>) -> Self {
        self.audit_metadata = value;
        self
    }
    pub fn criteria_details(mut self, value: Patch<Vec<DataFilteringDetails>>) -> Self {
        self.criteria_details = value;
        self
    }
    pub fn exception_rules(mut self, value: Patch<Vec<ExceptionRuleDTO>>) -> Self {
        self.exception_rules = value;
        self
    }
    pub fn exclusions(mut self, value: Patch<Exclusions>) -> Self {
        self.exclusions = value;
        self
    }
    pub fn rule1(mut self, value: Patch<DataFilteringRuleDTO>) -> Self {
        self.rule1 = value;
        self
    }
    pub fn rule2(mut self, value: Patch<DataFilteringRuleDTO>) -> Self {
        self.rule2 = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DataFilteringProfileResponse> {
        Ok(DataFilteringProfileResponse {
            id: self.id,
            name: self.name,
            description: self.description,
            tenant_id: self.tenant_id,
            r#type: self.r#type,
            data_profile_id: self.data_profile_id,
            direction: self.direction,
            file_based: self.file_based,
            non_file_based: self.non_file_based,
            log_severity: self.log_severity,
            scan_type: self.scan_type,
            is_end_user_coaching_enabled: self.is_end_user_coaching_enabled,
            is_granular_profile: self.is_granular_profile,
            is_parent_managed: self.is_parent_managed,
            euc_template_id: self.euc_template_id,
            version: self.version,
            file_type: self.file_type,
            audit_metadata: self.audit_metadata,
            criteria_details: self.criteria_details,
            exception_rules: self.exception_rules,
            exclusions: self.exclusions,
            rule1: self.rule1,
            rule2: self.rule2,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DataFilteringProfileResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DataFilteringProfileResponse::parse(value, mode)
    }
}
impl fmt::Debug for DataFilteringProfileResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataFilteringProfileResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for DataFilteringProfileResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataFilteringProfileResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008229`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DataFilteringProfileResponseScanType {
    Include,
    Exclude,
    Unknown(String),
}
impl DataFilteringProfileResponseScanType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Include => "include",
            Self::Exclude => "exclude",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for DataFilteringProfileResponseScanType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DataFilteringProfileResponseScanType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "include" => Self::Include,
            "exclude" => Self::Exclude,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for DataFilteringProfileResponseScanType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataFilteringProfileResponseScanType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008121`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DataFilteringRuleDTO {
    #[serde(rename = "action", default)]
    pub action: Patch<String>,
    #[serde(rename = "response_page", default)]
    pub response_page: Patch<String>,
    #[serde(rename = "show_rsp_page", default)]
    pub show_rsp_page: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DataFilteringRuleDTO {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["action", "response_page", "show_rsp_page"];
        if self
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
        if !self.response_page.is_unset() {
            map.serialize_entry("response_page", &self.response_page)?;
        }
        if !self.show_rsp_page.is_unset() {
            map.serialize_entry("show_rsp_page", &self.show_rsp_page)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DataFilteringRuleDTO {
    pub fn builder() -> DataFilteringRuleDTOBuilder {
        DataFilteringRuleDTOBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008121";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DataFilteringRuleDTOBuilder {
    action: Patch<String>,
    response_page: Patch<String>,
    show_rsp_page: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl DataFilteringRuleDTOBuilder {
    pub fn action(mut self, value: Patch<String>) -> Self {
        self.action = value;
        self
    }
    pub fn response_page(mut self, value: Patch<String>) -> Self {
        self.response_page = value;
        self
    }
    pub fn show_rsp_page(mut self, value: Patch<String>) -> Self {
        self.show_rsp_page = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DataFilteringRuleDTO> {
        Ok(DataFilteringRuleDTO {
            action: self.action,
            response_page: self.response_page,
            show_rsp_page: self.show_rsp_page,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DataFilteringRuleDTO> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DataFilteringRuleDTO::parse(value, mode)
    }
}
impl fmt::Debug for DataFilteringRuleDTOBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataFilteringRuleDTOBuilder([REDACTED])")
    }
}
impl fmt::Debug for DataFilteringRuleDTO {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataFilteringRuleDTO([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008307`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DataPatternConfidenceLevel {
    Low,
    Medium,
    High,
    Unknown(String),
}
impl DataPatternConfidenceLevel {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for DataPatternConfidenceLevel {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DataPatternConfidenceLevel {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "low" => Self::Low,
            "medium" => Self::Medium,
            "high" => Self::High,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for DataPatternConfidenceLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataPatternConfidenceLevel([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008328`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DataPatternDetectionConfig {
    #[serde(rename = "technique")]
    pub technique: DataPatternTechnique,
    #[serde(rename = "supported_confidence_levels", default)]
    pub supported_confidence_levels: Patch<Vec<DataPatternConfidenceLevel>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DataPatternDetectionConfig {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["technique", "supported_confidence_levels"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("technique", &self.technique)?;
        if !self.supported_confidence_levels.is_unset() {
            map.serialize_entry(
                "supported_confidence_levels",
                &self.supported_confidence_levels,
            )?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DataPatternDetectionConfig {
    pub fn builder() -> DataPatternDetectionConfigBuilder {
        DataPatternDetectionConfigBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008328";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DataPatternDetectionConfigBuilder {
    technique: Option<DataPatternTechnique>,
    supported_confidence_levels: Patch<Vec<DataPatternConfidenceLevel>>,
    extensions: Extensions<JsonValue>,
}
impl DataPatternDetectionConfigBuilder {
    pub fn technique(mut self, value: DataPatternTechnique) -> Self {
        self.technique = Some(value);
        self
    }
    pub fn supported_confidence_levels(
        mut self,
        value: Patch<Vec<DataPatternConfidenceLevel>>,
    ) -> Self {
        self.supported_confidence_levels = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DataPatternDetectionConfig> {
        Ok(DataPatternDetectionConfig {
            technique: self
                .technique
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            supported_confidence_levels: self.supported_confidence_levels,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DataPatternDetectionConfig> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DataPatternDetectionConfig::parse(value, mode)
    }
}
impl fmt::Debug for DataPatternDetectionConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataPatternDetectionConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for DataPatternDetectionConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataPatternDetectionConfig([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008308`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DataPatternLicenseType {
    Standard,
    Enterprise,
    Essentials,
    Unknown(String),
}
impl DataPatternLicenseType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Standard => "standard",
            Self::Enterprise => "enterprise",
            Self::Essentials => "essentials",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for DataPatternLicenseType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DataPatternLicenseType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "standard" => Self::Standard,
            "enterprise" => Self::Enterprise,
            "essentials" => Self::Essentials,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for DataPatternLicenseType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataPatternLicenseType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008333`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DataPatternMatchingRules {
    #[serde(rename = "delimiter", default)]
    pub delimiter: Patch<String>,
    #[serde(rename = "proximity_distance", default)]
    pub proximity_distance: Patch<FiniteNumber>,
    #[serde(rename = "proximity_keywords", default)]
    pub proximity_keywords: Patch<Vec<String>>,
    #[serde(rename = "regexes", default)]
    pub regexes: Patch<Vec<WeightedRegex>>,
    #[serde(rename = "metadata_criteria", default)]
    pub metadata_criteria: Patch<Vec<MetadataCriterion>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DataPatternMatchingRules {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "delimiter",
            "proximity_distance",
            "proximity_keywords",
            "regexes",
            "metadata_criteria",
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
        if !self.delimiter.is_unset() {
            map.serialize_entry("delimiter", &self.delimiter)?;
        }
        if !self.proximity_distance.is_unset() {
            map.serialize_entry("proximity_distance", &self.proximity_distance)?;
        }
        if !self.proximity_keywords.is_unset() {
            map.serialize_entry("proximity_keywords", &self.proximity_keywords)?;
        }
        if !self.regexes.is_unset() {
            map.serialize_entry("regexes", &self.regexes)?;
        }
        if !self.metadata_criteria.is_unset() {
            map.serialize_entry("metadata_criteria", &self.metadata_criteria)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DataPatternMatchingRules {
    pub fn builder() -> DataPatternMatchingRulesBuilder {
        DataPatternMatchingRulesBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008333";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DataPatternMatchingRulesBuilder {
    delimiter: Patch<String>,
    proximity_distance: Patch<FiniteNumber>,
    proximity_keywords: Patch<Vec<String>>,
    regexes: Patch<Vec<WeightedRegex>>,
    metadata_criteria: Patch<Vec<MetadataCriterion>>,
    extensions: Extensions<JsonValue>,
}
impl DataPatternMatchingRulesBuilder {
    pub fn delimiter(mut self, value: Patch<String>) -> Self {
        self.delimiter = value;
        self
    }
    pub fn proximity_distance(mut self, value: Patch<FiniteNumber>) -> Self {
        self.proximity_distance = value;
        self
    }
    pub fn proximity_keywords(mut self, value: Patch<Vec<String>>) -> Self {
        self.proximity_keywords = value;
        self
    }
    pub fn regexes(mut self, value: Patch<Vec<WeightedRegex>>) -> Self {
        self.regexes = value;
        self
    }
    pub fn metadata_criteria(mut self, value: Patch<Vec<MetadataCriterion>>) -> Self {
        self.metadata_criteria = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DataPatternMatchingRules> {
        Ok(DataPatternMatchingRules {
            delimiter: self.delimiter,
            proximity_distance: self.proximity_distance,
            proximity_keywords: self.proximity_keywords,
            regexes: self.regexes,
            metadata_criteria: self.metadata_criteria,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DataPatternMatchingRules> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DataPatternMatchingRules::parse(value, mode)
    }
}
impl fmt::Debug for DataPatternMatchingRulesBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataPatternMatchingRulesBuilder([REDACTED])")
    }
}
impl fmt::Debug for DataPatternMatchingRules {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataPatternMatchingRules([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008372`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DataPatternPatchRequest {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "type")]
    pub r#type: DataPatternType,
    #[serde(rename = "detection_config")]
    pub detection_config: DataPatternDetectionConfig,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "matching_rules", default)]
    pub matching_rules: Patch<DataPatternMatchingRules>,
    #[serde(rename = "tags", default)]
    pub tags: Patch<DataPatternTags>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DataPatternPatchRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "name",
            "type",
            "detection_config",
            "description",
            "matching_rules",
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
        map.serialize_entry("detection_config", &self.detection_config)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.matching_rules.is_unset() {
            map.serialize_entry("matching_rules", &self.matching_rules)?;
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
impl DataPatternPatchRequest {
    pub fn builder() -> DataPatternPatchRequestBuilder {
        DataPatternPatchRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008372";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DataPatternPatchRequestBuilder {
    name: Option<String>,
    r#type: Option<DataPatternType>,
    detection_config: Option<DataPatternDetectionConfig>,
    description: Patch<String>,
    matching_rules: Patch<DataPatternMatchingRules>,
    tags: Patch<DataPatternTags>,
    extensions: Extensions<JsonValue>,
}
impl DataPatternPatchRequestBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn r#type(mut self, value: DataPatternType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn detection_config(mut self, value: DataPatternDetectionConfig) -> Self {
        self.detection_config = Some(value);
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn matching_rules(mut self, value: Patch<DataPatternMatchingRules>) -> Self {
        self.matching_rules = value;
        self
    }
    pub fn tags(mut self, value: Patch<DataPatternTags>) -> Self {
        self.tags = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DataPatternPatchRequest> {
        Ok(DataPatternPatchRequest {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            detection_config: self
                .detection_config
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            matching_rules: self.matching_rules,
            tags: self.tags,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DataPatternPatchRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DataPatternPatchRequest::parse(value, mode)
    }
}
impl fmt::Debug for DataPatternPatchRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataPatternPatchRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for DataPatternPatchRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataPatternPatchRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008365`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DataPatternRequest {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "type")]
    pub r#type: DataPatternType,
    #[serde(rename = "detection_config")]
    pub detection_config: DataPatternDetectionConfig,
    #[serde(rename = "description", default)]
    pub description: Optional<String>,
    #[serde(rename = "matching_rules", default)]
    pub matching_rules: Optional<DataPatternMatchingRules>,
    #[serde(rename = "tags", default)]
    pub tags: Optional<DataPatternTags>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DataPatternRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "name",
            "type",
            "detection_config",
            "description",
            "matching_rules",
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
        map.serialize_entry("detection_config", &self.detection_config)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.matching_rules.is_unset() {
            map.serialize_entry("matching_rules", &self.matching_rules)?;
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
impl DataPatternRequest {
    pub fn builder() -> DataPatternRequestBuilder {
        DataPatternRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008365";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DataPatternRequestBuilder {
    name: Option<String>,
    r#type: Option<DataPatternType>,
    detection_config: Option<DataPatternDetectionConfig>,
    description: Optional<String>,
    matching_rules: Optional<DataPatternMatchingRules>,
    tags: Optional<DataPatternTags>,
    extensions: Extensions<JsonValue>,
}
impl DataPatternRequestBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn r#type(mut self, value: DataPatternType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn detection_config(mut self, value: DataPatternDetectionConfig) -> Self {
        self.detection_config = Some(value);
        self
    }
    pub fn description(mut self, value: Optional<String>) -> Self {
        self.description = value;
        self
    }
    pub fn matching_rules(mut self, value: Optional<DataPatternMatchingRules>) -> Self {
        self.matching_rules = value;
        self
    }
    pub fn tags(mut self, value: Optional<DataPatternTags>) -> Self {
        self.tags = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DataPatternRequest> {
        Ok(DataPatternRequest {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            detection_config: self
                .detection_config
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            matching_rules: self.matching_rules,
            tags: self.tags,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DataPatternRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DataPatternRequest::parse(value, mode)
    }
}
impl fmt::Debug for DataPatternRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataPatternRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for DataPatternRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataPatternRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008382`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DataPatternResponse {
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "tenant_id", default)]
    pub tenant_id: Patch<String>,
    #[serde(rename = "type", default)]
    pub r#type: Patch<DataPatternType>,
    #[serde(rename = "status", default)]
    pub status: Patch<DataPatternStatus>,
    #[serde(rename = "license_type", default)]
    pub license_type: Patch<DataPatternLicenseType>,
    #[serde(rename = "is_parent_managed", default)]
    pub is_parent_managed: Patch<bool>,
    #[serde(rename = "version", default)]
    pub version: Patch<FiniteNumber>,
    #[serde(rename = "detection_config", default)]
    pub detection_config: Patch<DataPatternDetectionConfig>,
    #[serde(rename = "matching_rules", default)]
    pub matching_rules: Patch<DataPatternMatchingRules>,
    #[serde(rename = "tags", default)]
    pub tags: Patch<DataPatternTags>,
    #[serde(rename = "audit_metadata", default)]
    pub audit_metadata: Patch<AuditResponse>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DataPatternResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "name",
            "description",
            "tenant_id",
            "type",
            "status",
            "license_type",
            "is_parent_managed",
            "version",
            "detection_config",
            "matching_rules",
            "tags",
            "audit_metadata",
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
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.tenant_id.is_unset() {
            map.serialize_entry("tenant_id", &self.tenant_id)?;
        }
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        if !self.license_type.is_unset() {
            map.serialize_entry("license_type", &self.license_type)?;
        }
        if !self.is_parent_managed.is_unset() {
            map.serialize_entry("is_parent_managed", &self.is_parent_managed)?;
        }
        if !self.version.is_unset() {
            map.serialize_entry("version", &self.version)?;
        }
        if !self.detection_config.is_unset() {
            map.serialize_entry("detection_config", &self.detection_config)?;
        }
        if !self.matching_rules.is_unset() {
            map.serialize_entry("matching_rules", &self.matching_rules)?;
        }
        if !self.tags.is_unset() {
            map.serialize_entry("tags", &self.tags)?;
        }
        if !self.audit_metadata.is_unset() {
            map.serialize_entry("audit_metadata", &self.audit_metadata)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DataPatternResponse {
    pub fn builder() -> DataPatternResponseBuilder {
        DataPatternResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008382";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DataPatternResponseBuilder {
    id: Patch<String>,
    name: Patch<String>,
    description: Patch<String>,
    tenant_id: Patch<String>,
    r#type: Patch<DataPatternType>,
    status: Patch<DataPatternStatus>,
    license_type: Patch<DataPatternLicenseType>,
    is_parent_managed: Patch<bool>,
    version: Patch<FiniteNumber>,
    detection_config: Patch<DataPatternDetectionConfig>,
    matching_rules: Patch<DataPatternMatchingRules>,
    tags: Patch<DataPatternTags>,
    audit_metadata: Patch<AuditResponse>,
    extensions: Extensions<JsonValue>,
}
impl DataPatternResponseBuilder {
    pub fn id(mut self, value: Patch<String>) -> Self {
        self.id = value;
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
    pub fn tenant_id(mut self, value: Patch<String>) -> Self {
        self.tenant_id = value;
        self
    }
    pub fn r#type(mut self, value: Patch<DataPatternType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn status(mut self, value: Patch<DataPatternStatus>) -> Self {
        self.status = value;
        self
    }
    pub fn license_type(mut self, value: Patch<DataPatternLicenseType>) -> Self {
        self.license_type = value;
        self
    }
    pub fn is_parent_managed(mut self, value: Patch<bool>) -> Self {
        self.is_parent_managed = value;
        self
    }
    pub fn version(mut self, value: Patch<FiniteNumber>) -> Self {
        self.version = value;
        self
    }
    pub fn detection_config(mut self, value: Patch<DataPatternDetectionConfig>) -> Self {
        self.detection_config = value;
        self
    }
    pub fn matching_rules(mut self, value: Patch<DataPatternMatchingRules>) -> Self {
        self.matching_rules = value;
        self
    }
    pub fn tags(mut self, value: Patch<DataPatternTags>) -> Self {
        self.tags = value;
        self
    }
    pub fn audit_metadata(mut self, value: Patch<AuditResponse>) -> Self {
        self.audit_metadata = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DataPatternResponse> {
        Ok(DataPatternResponse {
            id: self.id,
            name: self.name,
            description: self.description,
            tenant_id: self.tenant_id,
            r#type: self.r#type,
            status: self.status,
            license_type: self.license_type,
            is_parent_managed: self.is_parent_managed,
            version: self.version,
            detection_config: self.detection_config,
            matching_rules: self.matching_rules,
            tags: self.tags,
            audit_metadata: self.audit_metadata,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DataPatternResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DataPatternResponse::parse(value, mode)
    }
}
impl fmt::Debug for DataPatternResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataPatternResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for DataPatternResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataPatternResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008309`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DataPatternStatus {
    Active,
    Disabled,
    Deleted,
    Deprecated,
    Silent,
    Unknown(String),
}
impl DataPatternStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Active => "active",
            Self::Disabled => "disabled",
            Self::Deleted => "deleted",
            Self::Deprecated => "deprecated",
            Self::Silent => "silent",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for DataPatternStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DataPatternStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "active" => Self::Active,
            "disabled" => Self::Disabled,
            "deleted" => Self::Deleted,
            "deprecated" => Self::Deprecated,
            "silent" => Self::Silent,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for DataPatternStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataPatternStatus([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008351`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DataPatternTags {
    #[serde(rename = "classification", default)]
    pub classification: Patch<Vec<String>>,
    #[serde(rename = "compliance", default)]
    pub compliance: Patch<Vec<String>>,
    #[serde(rename = "geography", default)]
    pub geography: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DataPatternTags {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["classification", "compliance", "geography"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.classification.is_unset() {
            map.serialize_entry("classification", &self.classification)?;
        }
        if !self.compliance.is_unset() {
            map.serialize_entry("compliance", &self.compliance)?;
        }
        if !self.geography.is_unset() {
            map.serialize_entry("geography", &self.geography)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DataPatternTags {
    pub fn builder() -> DataPatternTagsBuilder {
        DataPatternTagsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008351";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DataPatternTagsBuilder {
    classification: Patch<Vec<String>>,
    compliance: Patch<Vec<String>>,
    geography: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl DataPatternTagsBuilder {
    pub fn classification(mut self, value: Patch<Vec<String>>) -> Self {
        self.classification = value;
        self
    }
    pub fn compliance(mut self, value: Patch<Vec<String>>) -> Self {
        self.compliance = value;
        self
    }
    pub fn geography(mut self, value: Patch<Vec<String>>) -> Self {
        self.geography = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DataPatternTags> {
        Ok(DataPatternTags {
            classification: self.classification,
            compliance: self.compliance,
            geography: self.geography,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<DataPatternTags> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DataPatternTags::parse(value, mode)
    }
}
impl fmt::Debug for DataPatternTagsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataPatternTagsBuilder([REDACTED])")
    }
}
impl fmt::Debug for DataPatternTags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataPatternTags([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008306`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DataPatternTechnique {
    Edm,
    DocumentFingerprint,
    TrainableClassifier,
    MlDocument,
    Regex,
    WeightedRegex,
    Ml,
    TitusTag,
    Wildfire,
    FileProperty,
    Dictionary,
    Pab,
    DocumentClassifier,
    Unknown(String),
}
impl DataPatternTechnique {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Edm => "edm",
            Self::DocumentFingerprint => "document_fingerprint",
            Self::TrainableClassifier => "trainable_classifier",
            Self::MlDocument => "ml_document",
            Self::Regex => "regex",
            Self::WeightedRegex => "weighted_regex",
            Self::Ml => "ml",
            Self::TitusTag => "titus_tag",
            Self::Wildfire => "wildfire",
            Self::FileProperty => "file_property",
            Self::Dictionary => "dictionary",
            Self::Pab => "pab",
            Self::DocumentClassifier => "document_classifier",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for DataPatternTechnique {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DataPatternTechnique {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "edm" => Self::Edm,
            "document_fingerprint" => Self::DocumentFingerprint,
            "trainable_classifier" => Self::TrainableClassifier,
            "ml_document" => Self::MlDocument,
            "regex" => Self::Regex,
            "weighted_regex" => Self::WeightedRegex,
            "ml" => Self::Ml,
            "titus_tag" => Self::TitusTag,
            "wildfire" => Self::Wildfire,
            "file_property" => Self::FileProperty,
            "dictionary" => Self::Dictionary,
            "pab" => Self::Pab,
            "document_classifier" => Self::DocumentClassifier,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for DataPatternTechnique {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataPatternTechnique([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008305`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DataPatternType {
    Predefined,
    Custom,
    FileProperty,
    Unknown(String),
}
impl DataPatternType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Predefined => "predefined",
            Self::Custom => "custom",
            Self::FileProperty => "file_property",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for DataPatternType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DataPatternType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "predefined" => Self::Predefined,
            "custom" => Self::Custom,
            "file_property" => Self::FileProperty,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for DataPatternType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataPatternType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008548`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DataProfilePatchRequest {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "profile_type")]
    pub profile_type: DataProfileType,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "detection_rules", default)]
    pub detection_rules: Patch<Vec<DetectionRule>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DataProfilePatchRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "profile_type", "description", "detection_rules"];
        if self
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
        map.serialize_entry("profile_type", &self.profile_type)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.detection_rules.is_unset() {
            map.serialize_entry("detection_rules", &self.detection_rules)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DataProfilePatchRequest {
    pub fn builder() -> DataProfilePatchRequestBuilder {
        DataProfilePatchRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008548";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DataProfilePatchRequestBuilder {
    name: Option<String>,
    profile_type: Option<DataProfileType>,
    description: Patch<String>,
    detection_rules: Patch<Vec<DetectionRule>>,
    extensions: Extensions<JsonValue>,
}
impl DataProfilePatchRequestBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn profile_type(mut self, value: DataProfileType) -> Self {
        self.profile_type = Some(value);
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn detection_rules(mut self, value: Patch<Vec<DetectionRule>>) -> Self {
        self.detection_rules = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DataProfilePatchRequest> {
        Ok(DataProfilePatchRequest {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            profile_type: self
                .profile_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            detection_rules: self.detection_rules,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DataProfilePatchRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DataProfilePatchRequest::parse(value, mode)
    }
}
impl fmt::Debug for DataProfilePatchRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataProfilePatchRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for DataProfilePatchRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataProfilePatchRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008557`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DataProfileResponse {
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "tenant_id", default)]
    pub tenant_id: Patch<String>,
    #[serde(rename = "type", default)]
    pub r#type: Patch<DataProfileSubtype>,
    #[serde(rename = "profile_status", default)]
    pub profile_status: Patch<DataProfileStatus>,
    #[serde(rename = "profile_type", default)]
    pub profile_type: Patch<DataProfileType>,
    #[serde(rename = "is_granular_data_profile", default)]
    pub is_granular_data_profile: Patch<bool>,
    #[serde(rename = "is_parent_managed", default)]
    pub is_parent_managed: Patch<bool>,
    #[serde(rename = "version", default)]
    pub version: Patch<FiniteNumber>,
    #[serde(rename = "advance_data_patterns_rule_request", default)]
    pub advance_data_patterns_rule_request: Patch<Vec<String>>,
    #[serde(rename = "detection_rules", default)]
    pub detection_rules: Patch<Vec<DetectionRule>>,
    #[serde(rename = "audit_metadata", default)]
    pub audit_metadata: Patch<AuditResponse>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DataProfileResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "name",
            "description",
            "tenant_id",
            "type",
            "profile_status",
            "profile_type",
            "is_granular_data_profile",
            "is_parent_managed",
            "version",
            "advance_data_patterns_rule_request",
            "detection_rules",
            "audit_metadata",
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
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.tenant_id.is_unset() {
            map.serialize_entry("tenant_id", &self.tenant_id)?;
        }
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        if !self.profile_status.is_unset() {
            map.serialize_entry("profile_status", &self.profile_status)?;
        }
        if !self.profile_type.is_unset() {
            map.serialize_entry("profile_type", &self.profile_type)?;
        }
        if !self.is_granular_data_profile.is_unset() {
            map.serialize_entry("is_granular_data_profile", &self.is_granular_data_profile)?;
        }
        if !self.is_parent_managed.is_unset() {
            map.serialize_entry("is_parent_managed", &self.is_parent_managed)?;
        }
        if !self.version.is_unset() {
            map.serialize_entry("version", &self.version)?;
        }
        if !self.advance_data_patterns_rule_request.is_unset() {
            map.serialize_entry(
                "advance_data_patterns_rule_request",
                &self.advance_data_patterns_rule_request,
            )?;
        }
        if !self.detection_rules.is_unset() {
            map.serialize_entry("detection_rules", &self.detection_rules)?;
        }
        if !self.audit_metadata.is_unset() {
            map.serialize_entry("audit_metadata", &self.audit_metadata)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DataProfileResponse {
    pub fn builder() -> DataProfileResponseBuilder {
        DataProfileResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_adopt2612_s008557";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DataProfileResponseBuilder {
    id: Patch<String>,
    name: Patch<String>,
    description: Patch<String>,
    tenant_id: Patch<String>,
    r#type: Patch<DataProfileSubtype>,
    profile_status: Patch<DataProfileStatus>,
    profile_type: Patch<DataProfileType>,
    is_granular_data_profile: Patch<bool>,
    is_parent_managed: Patch<bool>,
    version: Patch<FiniteNumber>,
    advance_data_patterns_rule_request: Patch<Vec<String>>,
    detection_rules: Patch<Vec<DetectionRule>>,
    audit_metadata: Patch<AuditResponse>,
    extensions: Extensions<JsonValue>,
}
impl DataProfileResponseBuilder {
    pub fn id(mut self, value: Patch<String>) -> Self {
        self.id = value;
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
    pub fn tenant_id(mut self, value: Patch<String>) -> Self {
        self.tenant_id = value;
        self
    }
    pub fn r#type(mut self, value: Patch<DataProfileSubtype>) -> Self {
        self.r#type = value;
        self
    }
    pub fn profile_status(mut self, value: Patch<DataProfileStatus>) -> Self {
        self.profile_status = value;
        self
    }
    pub fn profile_type(mut self, value: Patch<DataProfileType>) -> Self {
        self.profile_type = value;
        self
    }
    pub fn is_granular_data_profile(mut self, value: Patch<bool>) -> Self {
        self.is_granular_data_profile = value;
        self
    }
    pub fn is_parent_managed(mut self, value: Patch<bool>) -> Self {
        self.is_parent_managed = value;
        self
    }
    pub fn version(mut self, value: Patch<FiniteNumber>) -> Self {
        self.version = value;
        self
    }
    pub fn advance_data_patterns_rule_request(mut self, value: Patch<Vec<String>>) -> Self {
        self.advance_data_patterns_rule_request = value;
        self
    }
    pub fn detection_rules(mut self, value: Patch<Vec<DetectionRule>>) -> Self {
        self.detection_rules = value;
        self
    }
    pub fn audit_metadata(mut self, value: Patch<AuditResponse>) -> Self {
        self.audit_metadata = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DataProfileResponse> {
        Ok(DataProfileResponse {
            id: self.id,
            name: self.name,
            description: self.description,
            tenant_id: self.tenant_id,
            r#type: self.r#type,
            profile_status: self.profile_status,
            profile_type: self.profile_type,
            is_granular_data_profile: self.is_granular_data_profile,
            is_parent_managed: self.is_parent_managed,
            version: self.version,
            advance_data_patterns_rule_request: self.advance_data_patterns_rule_request,
            detection_rules: self.detection_rules,
            audit_metadata: self.audit_metadata,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DataProfileResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DataProfileResponse::parse(value, mode)
    }
}
impl fmt::Debug for DataProfileResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataProfileResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for DataProfileResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataProfileResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008444`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DataProfileStatus {
    Active,
    Disabled,
    Deleted,
    Unknown(String),
}
impl DataProfileStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Active => "active",
            Self::Disabled => "disabled",
            Self::Deleted => "deleted",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for DataProfileStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DataProfileStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "active" => Self::Active,
            "disabled" => Self::Disabled,
            "deleted" => Self::Deleted,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for DataProfileStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataProfileStatus([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008445`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DataProfileSubtype {
    Custom,
    Predefined,
    Unknown(String),
}
impl DataProfileSubtype {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Custom => "custom",
            Self::Predefined => "predefined",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for DataProfileSubtype {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DataProfileSubtype {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "custom" => Self::Custom,
            "predefined" => Self::Predefined,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for DataProfileSubtype {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataProfileSubtype([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008443`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DataProfileType {
    Basic,
    Advanced,
    Unknown(String),
}
impl DataProfileType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Basic => "basic",
            Self::Advanced => "advanced",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for DataProfileType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DataProfileType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "basic" => Self::Basic,
            "advanced" => Self::Advanced,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for DataProfileType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataProfileType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008529`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DefaultTreeDetectionRule {
    #[serde(rename = "rule_type")]
    pub rule_type: DefaultTreeDetectionRuleRuleType,
    #[serde(rename = "expression_tree", default)]
    pub expression_tree: Patch<ExpressionTreeNode>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DefaultTreeDetectionRule {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["rule_type", "expression_tree"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("rule_type", &self.rule_type)?;
        if !self.expression_tree.is_unset() {
            map.serialize_entry("expression_tree", &self.expression_tree)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DefaultTreeDetectionRule {
    pub fn builder() -> DefaultTreeDetectionRuleBuilder {
        DefaultTreeDetectionRuleBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008529";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DefaultTreeDetectionRuleBuilder {
    rule_type: Option<DefaultTreeDetectionRuleRuleType>,
    expression_tree: Patch<ExpressionTreeNode>,
    extensions: Extensions<JsonValue>,
}
impl DefaultTreeDetectionRuleBuilder {
    pub fn rule_type(mut self, value: DefaultTreeDetectionRuleRuleType) -> Self {
        self.rule_type = Some(value);
        self
    }
    pub fn expression_tree(mut self, value: Patch<ExpressionTreeNode>) -> Self {
        self.expression_tree = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DefaultTreeDetectionRule> {
        Ok(DefaultTreeDetectionRule {
            rule_type: self
                .rule_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            expression_tree: self.expression_tree,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DefaultTreeDetectionRule> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DefaultTreeDetectionRule::parse(value, mode)
    }
}
impl fmt::Debug for DefaultTreeDetectionRuleBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DefaultTreeDetectionRuleBuilder([REDACTED])")
    }
}
impl fmt::Debug for DefaultTreeDetectionRule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DefaultTreeDetectionRule([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008531`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DefaultTreeDetectionRuleRuleType {
    ExpressionTree,
}
impl DefaultTreeDetectionRuleRuleType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ExpressionTree => "expression_tree",
        }
    }
}
impl Serialize for DefaultTreeDetectionRuleRuleType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DefaultTreeDetectionRuleRuleType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "expression_tree" => Ok(Self::ExpressionTree),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for DefaultTreeDetectionRuleRuleType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DefaultTreeDetectionRuleRuleType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008089`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DestinationAttributes {
    #[serde(rename = "match_any", default)]
    pub match_any: Patch<bool>,
    #[serde(rename = "app_ids", default)]
    pub app_ids: Patch<Vec<String>>,
    #[serde(rename = "url_patterns", default)]
    pub url_patterns: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DestinationAttributes {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["match_any", "app_ids", "url_patterns"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.match_any.is_unset() {
            map.serialize_entry("match_any", &self.match_any)?;
        }
        if !self.app_ids.is_unset() {
            map.serialize_entry("app_ids", &self.app_ids)?;
        }
        if !self.url_patterns.is_unset() {
            map.serialize_entry("url_patterns", &self.url_patterns)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DestinationAttributes {
    pub fn builder() -> DestinationAttributesBuilder {
        DestinationAttributesBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008089";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DestinationAttributesBuilder {
    match_any: Patch<bool>,
    app_ids: Patch<Vec<String>>,
    url_patterns: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl DestinationAttributesBuilder {
    pub fn match_any(mut self, value: Patch<bool>) -> Self {
        self.match_any = value;
        self
    }
    pub fn app_ids(mut self, value: Patch<Vec<String>>) -> Self {
        self.app_ids = value;
        self
    }
    pub fn url_patterns(mut self, value: Patch<Vec<String>>) -> Self {
        self.url_patterns = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DestinationAttributes> {
        Ok(DestinationAttributes {
            match_any: self.match_any,
            app_ids: self.app_ids,
            url_patterns: self.url_patterns,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DestinationAttributes> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DestinationAttributes::parse(value, mode)
    }
}
impl fmt::Debug for DestinationAttributesBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DestinationAttributesBuilder([REDACTED])")
    }
}
impl fmt::Debug for DestinationAttributes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DestinationAttributes([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008539`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum DetectionRule {
    Variant1(DefaultTreeDetectionRule),
    Variant2(MultiProfileDetectionRule),
    Unknown(JsonValue),
}
impl fmt::Debug for DetectionRule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DetectionRule([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008446`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DetectionRuleItem {
    #[serde(rename = "detection_technique")]
    pub detection_technique: RuleItemDetectionTechnique,
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "version", default)]
    pub version: Patch<FiniteNumber>,
    #[serde(rename = "match_type", default)]
    pub match_type: Patch<RuleItemMatchType>,
    #[serde(rename = "by_unique_count", default)]
    pub by_unique_count: Patch<bool>,
    #[serde(rename = "confidence_level", default)]
    pub confidence_level: Patch<RuleItemConfidenceLevel>,
    #[serde(rename = "supported_confidence_levels", default)]
    pub supported_confidence_levels: Patch<Vec<RuleItemConfidenceLevel>>,
    #[serde(rename = "occurrence_count", default)]
    pub occurrence_count: Patch<FiniteNumber>,
    #[serde(rename = "occurrence_high", default)]
    pub occurrence_high: Patch<FiniteNumber>,
    #[serde(rename = "occurrence_low", default)]
    pub occurrence_low: Patch<FiniteNumber>,
    #[serde(rename = "occurrence_operator_type", default)]
    pub occurrence_operator_type: Patch<RuleItemOccurrenceOperatorType>,
    #[serde(rename = "score", default)]
    pub score: Patch<FiniteNumber>,
    #[serde(rename = "score_high", default)]
    pub score_high: Patch<FiniteNumber>,
    #[serde(rename = "score_low", default)]
    pub score_low: Patch<FiniteNumber>,
    #[serde(rename = "edm_dataset_id", default)]
    pub edm_dataset_id: Patch<String>,
    #[serde(rename = "primary_fields", default)]
    pub primary_fields: Patch<Vec<String>>,
    #[serde(rename = "primary_match_criteria", default)]
    pub primary_match_criteria: Patch<RuleItemEdmMatchCriteria>,
    #[serde(rename = "primary_match_any_count", default)]
    pub primary_match_any_count: Patch<FiniteNumber>,
    #[serde(rename = "secondary_fields", default)]
    pub secondary_fields: Patch<Vec<String>>,
    #[serde(rename = "secondary_match_criteria", default)]
    pub secondary_match_criteria: Patch<RuleItemEdmMatchCriteria>,
    #[serde(rename = "secondary_match_any_count", default)]
    pub secondary_match_any_count: Patch<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DetectionRuleItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "detection_technique",
            "id",
            "name",
            "description",
            "version",
            "match_type",
            "by_unique_count",
            "confidence_level",
            "supported_confidence_levels",
            "occurrence_count",
            "occurrence_high",
            "occurrence_low",
            "occurrence_operator_type",
            "score",
            "score_high",
            "score_low",
            "edm_dataset_id",
            "primary_fields",
            "primary_match_criteria",
            "primary_match_any_count",
            "secondary_fields",
            "secondary_match_criteria",
            "secondary_match_any_count",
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
        map.serialize_entry("detection_technique", &self.detection_technique)?;
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.version.is_unset() {
            map.serialize_entry("version", &self.version)?;
        }
        if !self.match_type.is_unset() {
            map.serialize_entry("match_type", &self.match_type)?;
        }
        if !self.by_unique_count.is_unset() {
            map.serialize_entry("by_unique_count", &self.by_unique_count)?;
        }
        if !self.confidence_level.is_unset() {
            map.serialize_entry("confidence_level", &self.confidence_level)?;
        }
        if !self.supported_confidence_levels.is_unset() {
            map.serialize_entry(
                "supported_confidence_levels",
                &self.supported_confidence_levels,
            )?;
        }
        if !self.occurrence_count.is_unset() {
            map.serialize_entry("occurrence_count", &self.occurrence_count)?;
        }
        if !self.occurrence_high.is_unset() {
            map.serialize_entry("occurrence_high", &self.occurrence_high)?;
        }
        if !self.occurrence_low.is_unset() {
            map.serialize_entry("occurrence_low", &self.occurrence_low)?;
        }
        if !self.occurrence_operator_type.is_unset() {
            map.serialize_entry("occurrence_operator_type", &self.occurrence_operator_type)?;
        }
        if !self.score.is_unset() {
            map.serialize_entry("score", &self.score)?;
        }
        if !self.score_high.is_unset() {
            map.serialize_entry("score_high", &self.score_high)?;
        }
        if !self.score_low.is_unset() {
            map.serialize_entry("score_low", &self.score_low)?;
        }
        if !self.edm_dataset_id.is_unset() {
            map.serialize_entry("edm_dataset_id", &self.edm_dataset_id)?;
        }
        if !self.primary_fields.is_unset() {
            map.serialize_entry("primary_fields", &self.primary_fields)?;
        }
        if !self.primary_match_criteria.is_unset() {
            map.serialize_entry("primary_match_criteria", &self.primary_match_criteria)?;
        }
        if !self.primary_match_any_count.is_unset() {
            map.serialize_entry("primary_match_any_count", &self.primary_match_any_count)?;
        }
        if !self.secondary_fields.is_unset() {
            map.serialize_entry("secondary_fields", &self.secondary_fields)?;
        }
        if !self.secondary_match_criteria.is_unset() {
            map.serialize_entry("secondary_match_criteria", &self.secondary_match_criteria)?;
        }
        if !self.secondary_match_any_count.is_unset() {
            map.serialize_entry("secondary_match_any_count", &self.secondary_match_any_count)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DetectionRuleItem {
    pub fn builder() -> DetectionRuleItemBuilder {
        DetectionRuleItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008446";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DetectionRuleItemBuilder {
    detection_technique: Option<RuleItemDetectionTechnique>,
    id: Patch<String>,
    name: Patch<String>,
    description: Patch<String>,
    version: Patch<FiniteNumber>,
    match_type: Patch<RuleItemMatchType>,
    by_unique_count: Patch<bool>,
    confidence_level: Patch<RuleItemConfidenceLevel>,
    supported_confidence_levels: Patch<Vec<RuleItemConfidenceLevel>>,
    occurrence_count: Patch<FiniteNumber>,
    occurrence_high: Patch<FiniteNumber>,
    occurrence_low: Patch<FiniteNumber>,
    occurrence_operator_type: Patch<RuleItemOccurrenceOperatorType>,
    score: Patch<FiniteNumber>,
    score_high: Patch<FiniteNumber>,
    score_low: Patch<FiniteNumber>,
    edm_dataset_id: Patch<String>,
    primary_fields: Patch<Vec<String>>,
    primary_match_criteria: Patch<RuleItemEdmMatchCriteria>,
    primary_match_any_count: Patch<FiniteNumber>,
    secondary_fields: Patch<Vec<String>>,
    secondary_match_criteria: Patch<RuleItemEdmMatchCriteria>,
    secondary_match_any_count: Patch<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl DetectionRuleItemBuilder {
    pub fn detection_technique(mut self, value: RuleItemDetectionTechnique) -> Self {
        self.detection_technique = Some(value);
        self
    }
    pub fn id(mut self, value: Patch<String>) -> Self {
        self.id = value;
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
    pub fn version(mut self, value: Patch<FiniteNumber>) -> Self {
        self.version = value;
        self
    }
    pub fn match_type(mut self, value: Patch<RuleItemMatchType>) -> Self {
        self.match_type = value;
        self
    }
    pub fn by_unique_count(mut self, value: Patch<bool>) -> Self {
        self.by_unique_count = value;
        self
    }
    pub fn confidence_level(mut self, value: Patch<RuleItemConfidenceLevel>) -> Self {
        self.confidence_level = value;
        self
    }
    pub fn supported_confidence_levels(
        mut self,
        value: Patch<Vec<RuleItemConfidenceLevel>>,
    ) -> Self {
        self.supported_confidence_levels = value;
        self
    }
    pub fn occurrence_count(mut self, value: Patch<FiniteNumber>) -> Self {
        self.occurrence_count = value;
        self
    }
    pub fn occurrence_high(mut self, value: Patch<FiniteNumber>) -> Self {
        self.occurrence_high = value;
        self
    }
    pub fn occurrence_low(mut self, value: Patch<FiniteNumber>) -> Self {
        self.occurrence_low = value;
        self
    }
    pub fn occurrence_operator_type(
        mut self,
        value: Patch<RuleItemOccurrenceOperatorType>,
    ) -> Self {
        self.occurrence_operator_type = value;
        self
    }
    pub fn score(mut self, value: Patch<FiniteNumber>) -> Self {
        self.score = value;
        self
    }
    pub fn score_high(mut self, value: Patch<FiniteNumber>) -> Self {
        self.score_high = value;
        self
    }
    pub fn score_low(mut self, value: Patch<FiniteNumber>) -> Self {
        self.score_low = value;
        self
    }
    pub fn edm_dataset_id(mut self, value: Patch<String>) -> Self {
        self.edm_dataset_id = value;
        self
    }
    pub fn primary_fields(mut self, value: Patch<Vec<String>>) -> Self {
        self.primary_fields = value;
        self
    }
    pub fn primary_match_criteria(mut self, value: Patch<RuleItemEdmMatchCriteria>) -> Self {
        self.primary_match_criteria = value;
        self
    }
    pub fn primary_match_any_count(mut self, value: Patch<FiniteNumber>) -> Self {
        self.primary_match_any_count = value;
        self
    }
    pub fn secondary_fields(mut self, value: Patch<Vec<String>>) -> Self {
        self.secondary_fields = value;
        self
    }
    pub fn secondary_match_criteria(mut self, value: Patch<RuleItemEdmMatchCriteria>) -> Self {
        self.secondary_match_criteria = value;
        self
    }
    pub fn secondary_match_any_count(mut self, value: Patch<FiniteNumber>) -> Self {
        self.secondary_match_any_count = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DetectionRuleItem> {
        Ok(DetectionRuleItem {
            detection_technique: self
                .detection_technique
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            id: self.id,
            name: self.name,
            description: self.description,
            version: self.version,
            match_type: self.match_type,
            by_unique_count: self.by_unique_count,
            confidence_level: self.confidence_level,
            supported_confidence_levels: self.supported_confidence_levels,
            occurrence_count: self.occurrence_count,
            occurrence_high: self.occurrence_high,
            occurrence_low: self.occurrence_low,
            occurrence_operator_type: self.occurrence_operator_type,
            score: self.score,
            score_high: self.score_high,
            score_low: self.score_low,
            edm_dataset_id: self.edm_dataset_id,
            primary_fields: self.primary_fields,
            primary_match_criteria: self.primary_match_criteria,
            primary_match_any_count: self.primary_match_any_count,
            secondary_fields: self.secondary_fields,
            secondary_match_criteria: self.secondary_match_criteria,
            secondary_match_any_count: self.secondary_match_any_count,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DetectionRuleItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DetectionRuleItem::parse(value, mode)
    }
}
impl fmt::Debug for DetectionRuleItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DetectionRuleItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for DetectionRuleItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DetectionRuleItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008617`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DictionaryCategory {
    Academic,
    Confidential,
    Employment,
    Financial,
    Government,
    Healthcare,
    Legal,
    Marketing,
    SourceCode,
    Unknown(String),
}
impl DictionaryCategory {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Academic => "Academic",
            Self::Confidential => "Confidential",
            Self::Employment => "Employment",
            Self::Financial => "Financial",
            Self::Government => "Government",
            Self::Healthcare => "Healthcare",
            Self::Legal => "Legal",
            Self::Marketing => "Marketing",
            Self::SourceCode => "Source Code",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for DictionaryCategory {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DictionaryCategory {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "Academic" => Self::Academic,
            "Confidential" => Self::Confidential,
            "Employment" => Self::Employment,
            "Financial" => Self::Financial,
            "Government" => Self::Government,
            "Healthcare" => Self::Healthcare,
            "Legal" => Self::Legal,
            "Marketing" => Self::Marketing,
            "Source Code" => Self::SourceCode,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for DictionaryCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DictionaryCategory([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008618`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DictionaryClassification {
    Pab,
    Endpoint,
    Unknown(String),
}
impl DictionaryClassification {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Pab => "pab",
            Self::Endpoint => "endpoint",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for DictionaryClassification {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DictionaryClassification {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "pab" => Self::Pab,
            "endpoint" => Self::Endpoint,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for DictionaryClassification {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DictionaryClassification([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008620`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DictionaryDetectionSubTechnique {
    Dnn,
    Gamma,
    MlGateway,
    Encoding,
    PasswordProtected,
    Encryption,
    Compression,
    Threshold,
    Unknown(String),
}
impl DictionaryDetectionSubTechnique {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Dnn => "dnn",
            Self::Gamma => "gamma",
            Self::MlGateway => "ml_gateway",
            Self::Encoding => "encoding",
            Self::PasswordProtected => "password_protected",
            Self::Encryption => "encryption",
            Self::Compression => "compression",
            Self::Threshold => "threshold",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for DictionaryDetectionSubTechnique {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DictionaryDetectionSubTechnique {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "dnn" => Self::Dnn,
            "gamma" => Self::Gamma,
            "ml_gateway" => Self::MlGateway,
            "encoding" => Self::Encoding,
            "password_protected" => Self::PasswordProtected,
            "encryption" => Self::Encryption,
            "compression" => Self::Compression,
            "threshold" => Self::Threshold,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for DictionaryDetectionSubTechnique {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DictionaryDetectionSubTechnique([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008619`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DictionaryDetectionTechnique {
    Edm,
    DocumentFingerprint,
    TrainableClassifier,
    MlDocument,
    Regex,
    WeightedRegex,
    Ml,
    TitusTag,
    Wildfire,
    FileProperty,
    Dictionary,
    Pab,
    DocumentClassifier,
    Unknown(String),
}
impl DictionaryDetectionTechnique {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Edm => "edm",
            Self::DocumentFingerprint => "document_fingerprint",
            Self::TrainableClassifier => "trainable_classifier",
            Self::MlDocument => "ml_document",
            Self::Regex => "regex",
            Self::WeightedRegex => "weighted_regex",
            Self::Ml => "ml",
            Self::TitusTag => "titus_tag",
            Self::Wildfire => "wildfire",
            Self::FileProperty => "file_property",
            Self::Dictionary => "dictionary",
            Self::Pab => "pab",
            Self::DocumentClassifier => "document_classifier",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for DictionaryDetectionTechnique {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DictionaryDetectionTechnique {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "edm" => Self::Edm,
            "document_fingerprint" => Self::DocumentFingerprint,
            "trainable_classifier" => Self::TrainableClassifier,
            "ml_document" => Self::MlDocument,
            "regex" => Self::Regex,
            "weighted_regex" => Self::WeightedRegex,
            "ml" => Self::Ml,
            "titus_tag" => Self::TitusTag,
            "wildfire" => Self::Wildfire,
            "file_property" => Self::FileProperty,
            "dictionary" => Self::Dictionary,
            "pab" => Self::Pab,
            "document_classifier" => Self::DocumentClassifier,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for DictionaryDetectionTechnique {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DictionaryDetectionTechnique([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008621`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DictionaryMetaDataDTO {
    #[serde(rename = "number_of_keywords", default)]
    pub number_of_keywords: Patch<FiniteNumber>,
    #[serde(rename = "original_file_name", default)]
    pub original_file_name: Patch<String>,
    #[serde(rename = "original_file_size_in_byte", default)]
    pub original_file_size_in_byte: Patch<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DictionaryMetaDataDTO {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "number_of_keywords",
            "original_file_name",
            "original_file_size_in_byte",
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
        if !self.number_of_keywords.is_unset() {
            map.serialize_entry("number_of_keywords", &self.number_of_keywords)?;
        }
        if !self.original_file_name.is_unset() {
            map.serialize_entry("original_file_name", &self.original_file_name)?;
        }
        if !self.original_file_size_in_byte.is_unset() {
            map.serialize_entry(
                "original_file_size_in_byte",
                &self.original_file_size_in_byte,
            )?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DictionaryMetaDataDTO {
    pub fn builder() -> DictionaryMetaDataDTOBuilder {
        DictionaryMetaDataDTOBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008621";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DictionaryMetaDataDTOBuilder {
    number_of_keywords: Patch<FiniteNumber>,
    original_file_name: Patch<String>,
    original_file_size_in_byte: Patch<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl DictionaryMetaDataDTOBuilder {
    pub fn number_of_keywords(mut self, value: Patch<FiniteNumber>) -> Self {
        self.number_of_keywords = value;
        self
    }
    pub fn original_file_name(mut self, value: Patch<String>) -> Self {
        self.original_file_name = value;
        self
    }
    pub fn original_file_size_in_byte(mut self, value: Patch<FiniteNumber>) -> Self {
        self.original_file_size_in_byte = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DictionaryMetaDataDTO> {
        Ok(DictionaryMetaDataDTO {
            number_of_keywords: self.number_of_keywords,
            original_file_name: self.original_file_name,
            original_file_size_in_byte: self.original_file_size_in_byte,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DictionaryMetaDataDTO> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DictionaryMetaDataDTO::parse(value, mode)
    }
}
impl fmt::Debug for DictionaryMetaDataDTOBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DictionaryMetaDataDTOBuilder([REDACTED])")
    }
}
impl fmt::Debug for DictionaryMetaDataDTO {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DictionaryMetaDataDTO([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008655`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DictionaryPatchRequest {
    #[serde(rename = "category")]
    pub category: DictionaryCategory,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "original_file_name")]
    pub original_file_name: String,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "is_case_sensitive", default)]
    pub is_case_sensitive: Patch<bool>,
    #[serde(rename = "region_name", default)]
    pub region_name: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DictionaryPatchRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "category",
            "name",
            "original_file_name",
            "description",
            "is_case_sensitive",
            "region_name",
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
        map.serialize_entry("category", &self.category)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("original_file_name", &self.original_file_name)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.is_case_sensitive.is_unset() {
            map.serialize_entry("is_case_sensitive", &self.is_case_sensitive)?;
        }
        if !self.region_name.is_unset() {
            map.serialize_entry("region_name", &self.region_name)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DictionaryPatchRequest {
    pub fn builder() -> DictionaryPatchRequestBuilder {
        DictionaryPatchRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008655";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DictionaryPatchRequestBuilder {
    category: Option<DictionaryCategory>,
    name: Option<String>,
    original_file_name: Option<String>,
    description: Patch<String>,
    is_case_sensitive: Patch<bool>,
    region_name: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl DictionaryPatchRequestBuilder {
    pub fn category(mut self, value: DictionaryCategory) -> Self {
        self.category = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn original_file_name(mut self, value: String) -> Self {
        self.original_file_name = Some(value);
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn is_case_sensitive(mut self, value: Patch<bool>) -> Self {
        self.is_case_sensitive = value;
        self
    }
    pub fn region_name(mut self, value: Patch<String>) -> Self {
        self.region_name = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DictionaryPatchRequest> {
        Ok(DictionaryPatchRequest {
            category: self
                .category
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            original_file_name: self
                .original_file_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            is_case_sensitive: self.is_case_sensitive,
            region_name: self.region_name,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DictionaryPatchRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DictionaryPatchRequest::parse(value, mode)
    }
}
impl fmt::Debug for DictionaryPatchRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DictionaryPatchRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for DictionaryPatchRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DictionaryPatchRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008645`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DictionaryRequest {
    #[serde(rename = "category")]
    pub category: DictionaryCategory,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "original_file_name")]
    pub original_file_name: String,
    #[serde(rename = "region_name")]
    pub region_name: String,
    #[serde(rename = "description", default)]
    pub description: Optional<String>,
    #[serde(rename = "is_case_sensitive", default)]
    pub is_case_sensitive: Optional<bool>,
    #[serde(rename = "type", default)]
    pub r#type: Optional<DictionaryType>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DictionaryRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "category",
            "name",
            "original_file_name",
            "region_name",
            "description",
            "is_case_sensitive",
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
        map.serialize_entry("category", &self.category)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("original_file_name", &self.original_file_name)?;
        map.serialize_entry("region_name", &self.region_name)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.is_case_sensitive.is_unset() {
            map.serialize_entry("is_case_sensitive", &self.is_case_sensitive)?;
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
impl DictionaryRequest {
    pub fn builder() -> DictionaryRequestBuilder {
        DictionaryRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008645";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DictionaryRequestBuilder {
    category: Option<DictionaryCategory>,
    name: Option<String>,
    original_file_name: Option<String>,
    region_name: Option<String>,
    description: Optional<String>,
    is_case_sensitive: Optional<bool>,
    r#type: Optional<DictionaryType>,
    extensions: Extensions<JsonValue>,
}
impl DictionaryRequestBuilder {
    pub fn category(mut self, value: DictionaryCategory) -> Self {
        self.category = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn original_file_name(mut self, value: String) -> Self {
        self.original_file_name = Some(value);
        self
    }
    pub fn region_name(mut self, value: String) -> Self {
        self.region_name = Some(value);
        self
    }
    pub fn description(mut self, value: Optional<String>) -> Self {
        self.description = value;
        self
    }
    pub fn is_case_sensitive(mut self, value: Optional<bool>) -> Self {
        self.is_case_sensitive = value;
        self
    }
    pub fn r#type(mut self, value: Optional<DictionaryType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DictionaryRequest> {
        Ok(DictionaryRequest {
            category: self
                .category
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            original_file_name: self
                .original_file_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            region_name: self
                .region_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            is_case_sensitive: self.is_case_sensitive,
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DictionaryRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DictionaryRequest::parse(value, mode)
    }
}
impl fmt::Debug for DictionaryRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DictionaryRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for DictionaryRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DictionaryRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008668`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DictionaryResponse {
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "category", default)]
    pub category: Patch<String>,
    #[serde(rename = "region_name", default)]
    pub region_name: Patch<String>,
    #[serde(rename = "type", default)]
    pub r#type: Patch<DictionaryType>,
    #[serde(rename = "is_case_sensitive", default)]
    pub is_case_sensitive: Patch<bool>,
    #[serde(rename = "is_parent_managed", default)]
    pub is_parent_managed: Patch<bool>,
    #[serde(rename = "detection_technique", default)]
    pub detection_technique: Patch<DictionaryDetectionTechnique>,
    #[serde(rename = "detection_sub_technique", default)]
    pub detection_sub_technique: Patch<DictionaryDetectionSubTechnique>,
    #[serde(rename = "dictionary_metadata", default)]
    pub dictionary_metadata: Patch<DictionaryMetaDataDTO>,
    #[serde(rename = "keywords", default)]
    pub keywords: Patch<Vec<String>>,
    #[serde(rename = "tags", default)]
    pub tags: Patch<DictionaryTags>,
    #[serde(rename = "attributes", default)]
    pub attributes: Patch<Vec<ResourceModelExtension>>,
    #[serde(rename = "audit_metadata", default)]
    pub audit_metadata: Patch<AuditResponse>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DictionaryResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "name",
            "description",
            "category",
            "region_name",
            "type",
            "is_case_sensitive",
            "is_parent_managed",
            "detection_technique",
            "detection_sub_technique",
            "dictionary_metadata",
            "keywords",
            "tags",
            "attributes",
            "audit_metadata",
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
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.category.is_unset() {
            map.serialize_entry("category", &self.category)?;
        }
        if !self.region_name.is_unset() {
            map.serialize_entry("region_name", &self.region_name)?;
        }
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        if !self.is_case_sensitive.is_unset() {
            map.serialize_entry("is_case_sensitive", &self.is_case_sensitive)?;
        }
        if !self.is_parent_managed.is_unset() {
            map.serialize_entry("is_parent_managed", &self.is_parent_managed)?;
        }
        if !self.detection_technique.is_unset() {
            map.serialize_entry("detection_technique", &self.detection_technique)?;
        }
        if !self.detection_sub_technique.is_unset() {
            map.serialize_entry("detection_sub_technique", &self.detection_sub_technique)?;
        }
        if !self.dictionary_metadata.is_unset() {
            map.serialize_entry("dictionary_metadata", &self.dictionary_metadata)?;
        }
        if !self.keywords.is_unset() {
            map.serialize_entry("keywords", &self.keywords)?;
        }
        if !self.tags.is_unset() {
            map.serialize_entry("tags", &self.tags)?;
        }
        if !self.attributes.is_unset() {
            map.serialize_entry("attributes", &self.attributes)?;
        }
        if !self.audit_metadata.is_unset() {
            map.serialize_entry("audit_metadata", &self.audit_metadata)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DictionaryResponse {
    pub fn builder() -> DictionaryResponseBuilder {
        DictionaryResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008668";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DictionaryResponseBuilder {
    id: Patch<String>,
    name: Patch<String>,
    description: Patch<String>,
    category: Patch<String>,
    region_name: Patch<String>,
    r#type: Patch<DictionaryType>,
    is_case_sensitive: Patch<bool>,
    is_parent_managed: Patch<bool>,
    detection_technique: Patch<DictionaryDetectionTechnique>,
    detection_sub_technique: Patch<DictionaryDetectionSubTechnique>,
    dictionary_metadata: Patch<DictionaryMetaDataDTO>,
    keywords: Patch<Vec<String>>,
    tags: Patch<DictionaryTags>,
    attributes: Patch<Vec<ResourceModelExtension>>,
    audit_metadata: Patch<AuditResponse>,
    extensions: Extensions<JsonValue>,
}
impl DictionaryResponseBuilder {
    pub fn id(mut self, value: Patch<String>) -> Self {
        self.id = value;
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
    pub fn category(mut self, value: Patch<String>) -> Self {
        self.category = value;
        self
    }
    pub fn region_name(mut self, value: Patch<String>) -> Self {
        self.region_name = value;
        self
    }
    pub fn r#type(mut self, value: Patch<DictionaryType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn is_case_sensitive(mut self, value: Patch<bool>) -> Self {
        self.is_case_sensitive = value;
        self
    }
    pub fn is_parent_managed(mut self, value: Patch<bool>) -> Self {
        self.is_parent_managed = value;
        self
    }
    pub fn detection_technique(mut self, value: Patch<DictionaryDetectionTechnique>) -> Self {
        self.detection_technique = value;
        self
    }
    pub fn detection_sub_technique(
        mut self,
        value: Patch<DictionaryDetectionSubTechnique>,
    ) -> Self {
        self.detection_sub_technique = value;
        self
    }
    pub fn dictionary_metadata(mut self, value: Patch<DictionaryMetaDataDTO>) -> Self {
        self.dictionary_metadata = value;
        self
    }
    pub fn keywords(mut self, value: Patch<Vec<String>>) -> Self {
        self.keywords = value;
        self
    }
    pub fn tags(mut self, value: Patch<DictionaryTags>) -> Self {
        self.tags = value;
        self
    }
    pub fn attributes(mut self, value: Patch<Vec<ResourceModelExtension>>) -> Self {
        self.attributes = value;
        self
    }
    pub fn audit_metadata(mut self, value: Patch<AuditResponse>) -> Self {
        self.audit_metadata = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DictionaryResponse> {
        Ok(DictionaryResponse {
            id: self.id,
            name: self.name,
            description: self.description,
            category: self.category,
            region_name: self.region_name,
            r#type: self.r#type,
            is_case_sensitive: self.is_case_sensitive,
            is_parent_managed: self.is_parent_managed,
            detection_technique: self.detection_technique,
            detection_sub_technique: self.detection_sub_technique,
            dictionary_metadata: self.dictionary_metadata,
            keywords: self.keywords,
            tags: self.tags,
            attributes: self.attributes,
            audit_metadata: self.audit_metadata,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DictionaryResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DictionaryResponse::parse(value, mode)
    }
}
impl fmt::Debug for DictionaryResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DictionaryResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for DictionaryResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DictionaryResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008632`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DictionaryTags {
    #[serde(rename = "classification", default)]
    pub classification: Patch<Vec<DictionaryClassification>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DictionaryTags {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["classification"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.classification.is_unset() {
            map.serialize_entry("classification", &self.classification)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DictionaryTags {
    pub fn builder() -> DictionaryTagsBuilder {
        DictionaryTagsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008632";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DictionaryTagsBuilder {
    classification: Patch<Vec<DictionaryClassification>>,
    extensions: Extensions<JsonValue>,
}
impl DictionaryTagsBuilder {
    pub fn classification(mut self, value: Patch<Vec<DictionaryClassification>>) -> Self {
        self.classification = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DictionaryTags> {
        Ok(DictionaryTags {
            classification: self.classification,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<DictionaryTags> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DictionaryTags::parse(value, mode)
    }
}
impl fmt::Debug for DictionaryTagsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DictionaryTagsBuilder([REDACTED])")
    }
}
impl fmt::Debug for DictionaryTags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DictionaryTags([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008616`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DictionaryType {
    Predefined,
    Custom,
    Unknown(String),
}
impl DictionaryType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Predefined => "predefined",
            Self::Custom => "custom",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for DictionaryType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DictionaryType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "predefined" => Self::Predefined,
            "custom" => Self::Custom,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for DictionaryType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DictionaryType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008102`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ExceptionRuleDTO {
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "action", default)]
    pub action: Patch<ExceptionRuleDTOAction>,
    #[serde(rename = "log_severity", default)]
    pub log_severity: Patch<ExceptionRuleDTOLogSeverity>,
    #[serde(rename = "data_profile_ids", default)]
    pub data_profile_ids: Patch<Vec<FiniteNumber>>,
    #[serde(rename = "destination_attributes", default)]
    pub destination_attributes: Patch<DestinationAttributes>,
    #[serde(rename = "source_attributes", default)]
    pub source_attributes: Patch<SourceAttributes>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ExceptionRuleDTO {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "action",
            "log_severity",
            "data_profile_ids",
            "destination_attributes",
            "source_attributes",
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
        if !self.action.is_unset() {
            map.serialize_entry("action", &self.action)?;
        }
        if !self.log_severity.is_unset() {
            map.serialize_entry("log_severity", &self.log_severity)?;
        }
        if !self.data_profile_ids.is_unset() {
            map.serialize_entry("data_profile_ids", &self.data_profile_ids)?;
        }
        if !self.destination_attributes.is_unset() {
            map.serialize_entry("destination_attributes", &self.destination_attributes)?;
        }
        if !self.source_attributes.is_unset() {
            map.serialize_entry("source_attributes", &self.source_attributes)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ExceptionRuleDTO {
    pub fn builder() -> ExceptionRuleDTOBuilder {
        ExceptionRuleDTOBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008102";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ExceptionRuleDTOBuilder {
    id: Patch<String>,
    action: Patch<ExceptionRuleDTOAction>,
    log_severity: Patch<ExceptionRuleDTOLogSeverity>,
    data_profile_ids: Patch<Vec<FiniteNumber>>,
    destination_attributes: Patch<DestinationAttributes>,
    source_attributes: Patch<SourceAttributes>,
    extensions: Extensions<JsonValue>,
}
impl ExceptionRuleDTOBuilder {
    pub fn id(mut self, value: Patch<String>) -> Self {
        self.id = value;
        self
    }
    pub fn action(mut self, value: Patch<ExceptionRuleDTOAction>) -> Self {
        self.action = value;
        self
    }
    pub fn log_severity(mut self, value: Patch<ExceptionRuleDTOLogSeverity>) -> Self {
        self.log_severity = value;
        self
    }
    pub fn data_profile_ids(mut self, value: Patch<Vec<FiniteNumber>>) -> Self {
        self.data_profile_ids = value;
        self
    }
    pub fn destination_attributes(mut self, value: Patch<DestinationAttributes>) -> Self {
        self.destination_attributes = value;
        self
    }
    pub fn source_attributes(mut self, value: Patch<SourceAttributes>) -> Self {
        self.source_attributes = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ExceptionRuleDTO> {
        Ok(ExceptionRuleDTO {
            id: self.id,
            action: self.action,
            log_severity: self.log_severity,
            data_profile_ids: self.data_profile_ids,
            destination_attributes: self.destination_attributes,
            source_attributes: self.source_attributes,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ExceptionRuleDTO> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ExceptionRuleDTO::parse(value, mode)
    }
}
impl fmt::Debug for ExceptionRuleDTOBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ExceptionRuleDTOBuilder([REDACTED])")
    }
}
impl fmt::Debug for ExceptionRuleDTO {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ExceptionRuleDTO([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008109`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ExceptionRuleDTOAction {
    ALLOW,
    ALERT,
    BLOCK,
    Unknown(String),
}
impl ExceptionRuleDTOAction {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ALLOW => "ALLOW",
            Self::ALERT => "ALERT",
            Self::BLOCK => "BLOCK",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for ExceptionRuleDTOAction {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ExceptionRuleDTOAction {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "ALLOW" => Self::ALLOW,
            "ALERT" => Self::ALERT,
            "BLOCK" => Self::BLOCK,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ExceptionRuleDTOAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ExceptionRuleDTOAction([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008112`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ExceptionRuleDTOLogSeverity {
    INFORMATIONAL,
    LOW,
    MEDIUM,
    HIGH,
    CRITICAL,
    Unknown(String),
}
impl ExceptionRuleDTOLogSeverity {
    pub fn as_str(&self) -> &str {
        match self {
            Self::INFORMATIONAL => "INFORMATIONAL",
            Self::LOW => "LOW",
            Self::MEDIUM => "MEDIUM",
            Self::HIGH => "HIGH",
            Self::CRITICAL => "CRITICAL",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for ExceptionRuleDTOLogSeverity {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ExceptionRuleDTOLogSeverity {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "INFORMATIONAL" => Self::INFORMATIONAL,
            "LOW" => Self::LOW,
            "MEDIUM" => Self::MEDIUM,
            "HIGH" => Self::HIGH,
            "CRITICAL" => Self::CRITICAL,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ExceptionRuleDTOLogSeverity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ExceptionRuleDTOLogSeverity([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008062`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct Exclusions {
    #[serde(rename = "app_exclusion_list", default)]
    pub app_exclusion_list: Patch<Vec<AppExclusion>>,
    #[serde(rename = "url_exclusion_list", default)]
    pub url_exclusion_list: Patch<Vec<URLExclusion>>,
    #[serde(rename = "exclusion_list", default)]
    pub exclusion_list: Patch<TypedMap<Vec<String>>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for Exclusions {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["app_exclusion_list", "url_exclusion_list", "exclusion_list"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.app_exclusion_list.is_unset() {
            map.serialize_entry("app_exclusion_list", &self.app_exclusion_list)?;
        }
        if !self.url_exclusion_list.is_unset() {
            map.serialize_entry("url_exclusion_list", &self.url_exclusion_list)?;
        }
        if !self.exclusion_list.is_unset() {
            map.serialize_entry("exclusion_list", &self.exclusion_list)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl Exclusions {
    pub fn builder() -> ExclusionsBuilder {
        ExclusionsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008062";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ExclusionsBuilder {
    app_exclusion_list: Patch<Vec<AppExclusion>>,
    url_exclusion_list: Patch<Vec<URLExclusion>>,
    exclusion_list: Patch<TypedMap<Vec<String>>>,
    extensions: Extensions<JsonValue>,
}
impl ExclusionsBuilder {
    pub fn app_exclusion_list(mut self, value: Patch<Vec<AppExclusion>>) -> Self {
        self.app_exclusion_list = value;
        self
    }
    pub fn url_exclusion_list(mut self, value: Patch<Vec<URLExclusion>>) -> Self {
        self.url_exclusion_list = value;
        self
    }
    pub fn exclusion_list(mut self, value: Patch<TypedMap<Vec<String>>>) -> Self {
        self.exclusion_list = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<Exclusions> {
        Ok(Exclusions {
            app_exclusion_list: self.app_exclusion_list,
            url_exclusion_list: self.url_exclusion_list,
            exclusion_list: self.exclusion_list,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<Exclusions> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        Exclusions::parse(value, mode)
    }
}
impl fmt::Debug for ExclusionsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ExclusionsBuilder([REDACTED])")
    }
}
impl fmt::Debug for Exclusions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Exclusions([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008437`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ExpressionOperatorType {
    And,
    Or,
    Not,
    AndNot,
    OrNot,
    Unknown(String),
}
impl ExpressionOperatorType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::And => "and",
            Self::Or => "or",
            Self::Not => "not",
            Self::AndNot => "and_not",
            Self::OrNot => "or_not",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for ExpressionOperatorType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ExpressionOperatorType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "and" => Self::And,
            "or" => Self::Or,
            "not" => Self::Not,
            "and_not" => Self::AndNot,
            "or_not" => Self::OrNot,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ExpressionOperatorType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ExpressionOperatorType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008511`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ExpressionTreeNode {
    #[serde(rename = "operator_type", default)]
    pub operator_type: Patch<ExpressionOperatorType>,
    #[serde(rename = "rule_item", default)]
    pub rule_item: Patch<DetectionRuleItem>,
    #[serde(rename = "sub_expressions", default)]
    pub sub_expressions: Patch<Vec<ExpressionTreeNode>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ExpressionTreeNode {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["operator_type", "rule_item", "sub_expressions"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.operator_type.is_unset() {
            map.serialize_entry("operator_type", &self.operator_type)?;
        }
        if !self.rule_item.is_unset() {
            map.serialize_entry("rule_item", &self.rule_item)?;
        }
        if !self.sub_expressions.is_unset() {
            map.serialize_entry("sub_expressions", &self.sub_expressions)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ExpressionTreeNode {
    pub fn builder() -> ExpressionTreeNodeBuilder {
        ExpressionTreeNodeBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008511";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ExpressionTreeNodeBuilder {
    operator_type: Patch<ExpressionOperatorType>,
    rule_item: Patch<DetectionRuleItem>,
    sub_expressions: Patch<Vec<ExpressionTreeNode>>,
    extensions: Extensions<JsonValue>,
}
impl ExpressionTreeNodeBuilder {
    pub fn operator_type(mut self, value: Patch<ExpressionOperatorType>) -> Self {
        self.operator_type = value;
        self
    }
    pub fn rule_item(mut self, value: Patch<DetectionRuleItem>) -> Self {
        self.rule_item = value;
        self
    }
    pub fn sub_expressions(mut self, value: Patch<Vec<ExpressionTreeNode>>) -> Self {
        self.sub_expressions = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ExpressionTreeNode> {
        Ok(ExpressionTreeNode {
            operator_type: self.operator_type,
            rule_item: self.rule_item,
            sub_expressions: self.sub_expressions,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ExpressionTreeNode> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ExpressionTreeNode::parse(value, mode)
    }
}
impl fmt::Debug for ExpressionTreeNodeBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ExpressionTreeNodeBuilder([REDACTED])")
    }
}
impl fmt::Debug for ExpressionTreeNode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ExpressionTreeNode([REDACTED])")
    }
}

/// Native generic presence/open-string equivalent.
pub type JsonNullable<T> = Patch<T>;

/// Native typed contract for frozen schema `s008315`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct MetadataCriterion {
    #[serde(rename = "comparisonOperatorType", default)]
    pub comparison_operator_type: Patch<ComparisonOperatorType>,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "type", default)]
    pub r#type: Patch<String>,
    #[serde(rename = "value", default)]
    pub value: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for MetadataCriterion {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["comparisonOperatorType", "name", "type", "value"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.comparison_operator_type.is_unset() {
            map.serialize_entry("comparisonOperatorType", &self.comparison_operator_type)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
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
impl MetadataCriterion {
    pub fn builder() -> MetadataCriterionBuilder {
        MetadataCriterionBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008315";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct MetadataCriterionBuilder {
    comparison_operator_type: Patch<ComparisonOperatorType>,
    name: Patch<String>,
    r#type: Patch<String>,
    value: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl MetadataCriterionBuilder {
    pub fn comparison_operator_type(mut self, value: Patch<ComparisonOperatorType>) -> Self {
        self.comparison_operator_type = value;
        self
    }
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn r#type(mut self, value: Patch<String>) -> Self {
        self.r#type = value;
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
    pub fn build(self) -> crate::Result<MetadataCriterion> {
        Ok(MetadataCriterion {
            comparison_operator_type: self.comparison_operator_type,
            name: self.name,
            r#type: self.r#type,
            value: self.value,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<MetadataCriterion> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        MetadataCriterion::parse(value, mode)
    }
}
impl fmt::Debug for MetadataCriterionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MetadataCriterionBuilder([REDACTED])")
    }
}
impl fmt::Debug for MetadataCriterion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MetadataCriterion([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008521`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct MultiProfileDataNode {
    #[serde(rename = "data_profile_ids", default)]
    pub data_profile_ids: Patch<Vec<FiniteNumber>>,
    #[serde(rename = "operator_type", default)]
    pub operator_type: Patch<ExpressionOperatorType>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for MultiProfileDataNode {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["data_profile_ids", "operator_type"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.data_profile_ids.is_unset() {
            map.serialize_entry("data_profile_ids", &self.data_profile_ids)?;
        }
        if !self.operator_type.is_unset() {
            map.serialize_entry("operator_type", &self.operator_type)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl MultiProfileDataNode {
    pub fn builder() -> MultiProfileDataNodeBuilder {
        MultiProfileDataNodeBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008521";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct MultiProfileDataNodeBuilder {
    data_profile_ids: Patch<Vec<FiniteNumber>>,
    operator_type: Patch<ExpressionOperatorType>,
    extensions: Extensions<JsonValue>,
}
impl MultiProfileDataNodeBuilder {
    pub fn data_profile_ids(mut self, value: Patch<Vec<FiniteNumber>>) -> Self {
        self.data_profile_ids = value;
        self
    }
    pub fn operator_type(mut self, value: Patch<ExpressionOperatorType>) -> Self {
        self.operator_type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<MultiProfileDataNode> {
        Ok(MultiProfileDataNode {
            data_profile_ids: self.data_profile_ids,
            operator_type: self.operator_type,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<MultiProfileDataNode> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        MultiProfileDataNode::parse(value, mode)
    }
}
impl fmt::Debug for MultiProfileDataNodeBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MultiProfileDataNodeBuilder([REDACTED])")
    }
}
impl fmt::Debug for MultiProfileDataNode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MultiProfileDataNode([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008534`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct MultiProfileDetectionRule {
    #[serde(rename = "rule_type")]
    pub rule_type: MultiProfileDetectionRuleRuleType,
    #[serde(rename = "multi_profile", default)]
    pub multi_profile: Patch<MultiProfileDataNode>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for MultiProfileDetectionRule {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["rule_type", "multi_profile"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("rule_type", &self.rule_type)?;
        if !self.multi_profile.is_unset() {
            map.serialize_entry("multi_profile", &self.multi_profile)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl MultiProfileDetectionRule {
    pub fn builder() -> MultiProfileDetectionRuleBuilder {
        MultiProfileDetectionRuleBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008534";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct MultiProfileDetectionRuleBuilder {
    rule_type: Option<MultiProfileDetectionRuleRuleType>,
    multi_profile: Patch<MultiProfileDataNode>,
    extensions: Extensions<JsonValue>,
}
impl MultiProfileDetectionRuleBuilder {
    pub fn rule_type(mut self, value: MultiProfileDetectionRuleRuleType) -> Self {
        self.rule_type = Some(value);
        self
    }
    pub fn multi_profile(mut self, value: Patch<MultiProfileDataNode>) -> Self {
        self.multi_profile = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<MultiProfileDetectionRule> {
        Ok(MultiProfileDetectionRule {
            rule_type: self
                .rule_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            multi_profile: self.multi_profile,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<MultiProfileDetectionRule> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        MultiProfileDetectionRule::parse(value, mode)
    }
}
impl fmt::Debug for MultiProfileDetectionRuleBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MultiProfileDetectionRuleBuilder([REDACTED])")
    }
}
impl fmt::Debug for MultiProfileDetectionRule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MultiProfileDetectionRule([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008536`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum MultiProfileDetectionRuleRuleType {
    MultiProfile,
}
impl MultiProfileDetectionRuleRuleType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::MultiProfile => "multi_profile",
        }
    }
}
impl Serialize for MultiProfileDetectionRuleRuleType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for MultiProfileDetectionRuleRuleType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "multi_profile" => Ok(Self::MultiProfile),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for MultiProfileDetectionRuleRuleType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MultiProfileDetectionRuleRuleType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008263`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PageDataFilteringProfileResponse {
    #[serde(rename = "content")]
    pub content: Vec<DataFilteringProfileResponse>,
    #[serde(rename = "empty", default)]
    pub empty: Optional<bool>,
    #[serde(rename = "first", default)]
    pub first: Optional<bool>,
    #[serde(rename = "last", default)]
    pub last: Optional<bool>,
    #[serde(rename = "number", default)]
    pub number: Optional<FiniteNumber>,
    #[serde(rename = "numberOfElements", default)]
    pub number_of_elements: Optional<FiniteNumber>,
    #[serde(rename = "pageable", default)]
    pub pageable: Optional<PageableObject>,
    #[serde(rename = "size", default)]
    pub size: Optional<FiniteNumber>,
    #[serde(rename = "sort", default)]
    pub sort: Optional<SortObject>,
    #[serde(rename = "totalElements", default)]
    pub total_elements: Optional<FiniteNumber>,
    #[serde(rename = "totalPages", default)]
    pub total_pages: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PageDataFilteringProfileResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "content",
            "empty",
            "first",
            "last",
            "number",
            "numberOfElements",
            "pageable",
            "size",
            "sort",
            "totalElements",
            "totalPages",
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
        map.serialize_entry("content", &self.content)?;
        if !self.empty.is_unset() {
            map.serialize_entry("empty", &self.empty)?;
        }
        if !self.first.is_unset() {
            map.serialize_entry("first", &self.first)?;
        }
        if !self.last.is_unset() {
            map.serialize_entry("last", &self.last)?;
        }
        if !self.number.is_unset() {
            map.serialize_entry("number", &self.number)?;
        }
        if !self.number_of_elements.is_unset() {
            map.serialize_entry("numberOfElements", &self.number_of_elements)?;
        }
        if !self.pageable.is_unset() {
            map.serialize_entry("pageable", &self.pageable)?;
        }
        if !self.size.is_unset() {
            map.serialize_entry("size", &self.size)?;
        }
        if !self.sort.is_unset() {
            map.serialize_entry("sort", &self.sort)?;
        }
        if !self.total_elements.is_unset() {
            map.serialize_entry("totalElements", &self.total_elements)?;
        }
        if !self.total_pages.is_unset() {
            map.serialize_entry("totalPages", &self.total_pages)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PageDataFilteringProfileResponse {
    pub fn builder() -> PageDataFilteringProfileResponseBuilder {
        PageDataFilteringProfileResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008263";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PageDataFilteringProfileResponseBuilder {
    content: Option<Vec<DataFilteringProfileResponse>>,
    empty: Optional<bool>,
    first: Optional<bool>,
    last: Optional<bool>,
    number: Optional<FiniteNumber>,
    number_of_elements: Optional<FiniteNumber>,
    pageable: Optional<PageableObject>,
    size: Optional<FiniteNumber>,
    sort: Optional<SortObject>,
    total_elements: Optional<FiniteNumber>,
    total_pages: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl PageDataFilteringProfileResponseBuilder {
    pub fn content(mut self, value: Vec<DataFilteringProfileResponse>) -> Self {
        self.content = Some(value);
        self
    }
    pub fn empty(mut self, value: Optional<bool>) -> Self {
        self.empty = value;
        self
    }
    pub fn first(mut self, value: Optional<bool>) -> Self {
        self.first = value;
        self
    }
    pub fn last(mut self, value: Optional<bool>) -> Self {
        self.last = value;
        self
    }
    pub fn number(mut self, value: Optional<FiniteNumber>) -> Self {
        self.number = value;
        self
    }
    pub fn number_of_elements(mut self, value: Optional<FiniteNumber>) -> Self {
        self.number_of_elements = value;
        self
    }
    pub fn pageable(mut self, value: Optional<PageableObject>) -> Self {
        self.pageable = value;
        self
    }
    pub fn size(mut self, value: Optional<FiniteNumber>) -> Self {
        self.size = value;
        self
    }
    pub fn sort(mut self, value: Optional<SortObject>) -> Self {
        self.sort = value;
        self
    }
    pub fn total_elements(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total_elements = value;
        self
    }
    pub fn total_pages(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total_pages = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PageDataFilteringProfileResponse> {
        Ok(PageDataFilteringProfileResponse {
            content: self
                .content
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            empty: self.empty,
            first: self.first,
            last: self.last,
            number: self.number,
            number_of_elements: self.number_of_elements,
            pageable: self.pageable,
            size: self.size,
            sort: self.sort,
            total_elements: self.total_elements,
            total_pages: self.total_pages,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<PageDataFilteringProfileResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        PageDataFilteringProfileResponse::parse(value, mode)
    }
}
impl fmt::Debug for PageDataFilteringProfileResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PageDataFilteringProfileResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for PageDataFilteringProfileResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PageDataFilteringProfileResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008416`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PageDataPatternResponse {
    #[serde(rename = "content")]
    pub content: Vec<DataPatternResponse>,
    #[serde(rename = "empty", default)]
    pub empty: Optional<bool>,
    #[serde(rename = "first", default)]
    pub first: Optional<bool>,
    #[serde(rename = "last", default)]
    pub last: Optional<bool>,
    #[serde(rename = "number", default)]
    pub number: Optional<FiniteNumber>,
    #[serde(rename = "numberOfElements", default)]
    pub number_of_elements: Optional<FiniteNumber>,
    #[serde(rename = "pageable", default)]
    pub pageable: Optional<PageableObject>,
    #[serde(rename = "size", default)]
    pub size: Optional<FiniteNumber>,
    #[serde(rename = "sort", default)]
    pub sort: Optional<SortObject>,
    #[serde(rename = "totalElements", default)]
    pub total_elements: Optional<FiniteNumber>,
    #[serde(rename = "totalPages", default)]
    pub total_pages: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PageDataPatternResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "content",
            "empty",
            "first",
            "last",
            "number",
            "numberOfElements",
            "pageable",
            "size",
            "sort",
            "totalElements",
            "totalPages",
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
        map.serialize_entry("content", &self.content)?;
        if !self.empty.is_unset() {
            map.serialize_entry("empty", &self.empty)?;
        }
        if !self.first.is_unset() {
            map.serialize_entry("first", &self.first)?;
        }
        if !self.last.is_unset() {
            map.serialize_entry("last", &self.last)?;
        }
        if !self.number.is_unset() {
            map.serialize_entry("number", &self.number)?;
        }
        if !self.number_of_elements.is_unset() {
            map.serialize_entry("numberOfElements", &self.number_of_elements)?;
        }
        if !self.pageable.is_unset() {
            map.serialize_entry("pageable", &self.pageable)?;
        }
        if !self.size.is_unset() {
            map.serialize_entry("size", &self.size)?;
        }
        if !self.sort.is_unset() {
            map.serialize_entry("sort", &self.sort)?;
        }
        if !self.total_elements.is_unset() {
            map.serialize_entry("totalElements", &self.total_elements)?;
        }
        if !self.total_pages.is_unset() {
            map.serialize_entry("totalPages", &self.total_pages)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PageDataPatternResponse {
    pub fn builder() -> PageDataPatternResponseBuilder {
        PageDataPatternResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008416";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PageDataPatternResponseBuilder {
    content: Option<Vec<DataPatternResponse>>,
    empty: Optional<bool>,
    first: Optional<bool>,
    last: Optional<bool>,
    number: Optional<FiniteNumber>,
    number_of_elements: Optional<FiniteNumber>,
    pageable: Optional<PageableObject>,
    size: Optional<FiniteNumber>,
    sort: Optional<SortObject>,
    total_elements: Optional<FiniteNumber>,
    total_pages: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl PageDataPatternResponseBuilder {
    pub fn content(mut self, value: Vec<DataPatternResponse>) -> Self {
        self.content = Some(value);
        self
    }
    pub fn empty(mut self, value: Optional<bool>) -> Self {
        self.empty = value;
        self
    }
    pub fn first(mut self, value: Optional<bool>) -> Self {
        self.first = value;
        self
    }
    pub fn last(mut self, value: Optional<bool>) -> Self {
        self.last = value;
        self
    }
    pub fn number(mut self, value: Optional<FiniteNumber>) -> Self {
        self.number = value;
        self
    }
    pub fn number_of_elements(mut self, value: Optional<FiniteNumber>) -> Self {
        self.number_of_elements = value;
        self
    }
    pub fn pageable(mut self, value: Optional<PageableObject>) -> Self {
        self.pageable = value;
        self
    }
    pub fn size(mut self, value: Optional<FiniteNumber>) -> Self {
        self.size = value;
        self
    }
    pub fn sort(mut self, value: Optional<SortObject>) -> Self {
        self.sort = value;
        self
    }
    pub fn total_elements(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total_elements = value;
        self
    }
    pub fn total_pages(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total_pages = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PageDataPatternResponse> {
        Ok(PageDataPatternResponse {
            content: self
                .content
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            empty: self.empty,
            first: self.first,
            last: self.last,
            number: self.number,
            number_of_elements: self.number_of_elements,
            pageable: self.pageable,
            size: self.size,
            sort: self.sort,
            total_elements: self.total_elements,
            total_pages: self.total_pages,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<PageDataPatternResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        PageDataPatternResponse::parse(value, mode)
    }
}
impl fmt::Debug for PageDataPatternResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PageDataPatternResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for PageDataPatternResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PageDataPatternResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008595`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PageDataProfileResponse {
    #[serde(rename = "content")]
    pub content: Vec<DataProfileResponse>,
    #[serde(rename = "empty", default)]
    pub empty: Optional<bool>,
    #[serde(rename = "first", default)]
    pub first: Optional<bool>,
    #[serde(rename = "last", default)]
    pub last: Optional<bool>,
    #[serde(rename = "number", default)]
    pub number: Optional<FiniteNumber>,
    #[serde(rename = "numberOfElements", default)]
    pub number_of_elements: Optional<FiniteNumber>,
    #[serde(rename = "pageable", default)]
    pub pageable: Optional<PageableObject>,
    #[serde(rename = "size", default)]
    pub size: Optional<FiniteNumber>,
    #[serde(rename = "sort", default)]
    pub sort: Optional<SortObject>,
    #[serde(rename = "totalElements", default)]
    pub total_elements: Optional<FiniteNumber>,
    #[serde(rename = "totalPages", default)]
    pub total_pages: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PageDataProfileResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "content",
            "empty",
            "first",
            "last",
            "number",
            "numberOfElements",
            "pageable",
            "size",
            "sort",
            "totalElements",
            "totalPages",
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
        map.serialize_entry("content", &self.content)?;
        if !self.empty.is_unset() {
            map.serialize_entry("empty", &self.empty)?;
        }
        if !self.first.is_unset() {
            map.serialize_entry("first", &self.first)?;
        }
        if !self.last.is_unset() {
            map.serialize_entry("last", &self.last)?;
        }
        if !self.number.is_unset() {
            map.serialize_entry("number", &self.number)?;
        }
        if !self.number_of_elements.is_unset() {
            map.serialize_entry("numberOfElements", &self.number_of_elements)?;
        }
        if !self.pageable.is_unset() {
            map.serialize_entry("pageable", &self.pageable)?;
        }
        if !self.size.is_unset() {
            map.serialize_entry("size", &self.size)?;
        }
        if !self.sort.is_unset() {
            map.serialize_entry("sort", &self.sort)?;
        }
        if !self.total_elements.is_unset() {
            map.serialize_entry("totalElements", &self.total_elements)?;
        }
        if !self.total_pages.is_unset() {
            map.serialize_entry("totalPages", &self.total_pages)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PageDataProfileResponse {
    pub fn builder() -> PageDataProfileResponseBuilder {
        PageDataProfileResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_adopt2612_s008595";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PageDataProfileResponseBuilder {
    content: Option<Vec<DataProfileResponse>>,
    empty: Optional<bool>,
    first: Optional<bool>,
    last: Optional<bool>,
    number: Optional<FiniteNumber>,
    number_of_elements: Optional<FiniteNumber>,
    pageable: Optional<PageableObject>,
    size: Optional<FiniteNumber>,
    sort: Optional<SortObject>,
    total_elements: Optional<FiniteNumber>,
    total_pages: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl PageDataProfileResponseBuilder {
    pub fn content(mut self, value: Vec<DataProfileResponse>) -> Self {
        self.content = Some(value);
        self
    }
    pub fn empty(mut self, value: Optional<bool>) -> Self {
        self.empty = value;
        self
    }
    pub fn first(mut self, value: Optional<bool>) -> Self {
        self.first = value;
        self
    }
    pub fn last(mut self, value: Optional<bool>) -> Self {
        self.last = value;
        self
    }
    pub fn number(mut self, value: Optional<FiniteNumber>) -> Self {
        self.number = value;
        self
    }
    pub fn number_of_elements(mut self, value: Optional<FiniteNumber>) -> Self {
        self.number_of_elements = value;
        self
    }
    pub fn pageable(mut self, value: Optional<PageableObject>) -> Self {
        self.pageable = value;
        self
    }
    pub fn size(mut self, value: Optional<FiniteNumber>) -> Self {
        self.size = value;
        self
    }
    pub fn sort(mut self, value: Optional<SortObject>) -> Self {
        self.sort = value;
        self
    }
    pub fn total_elements(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total_elements = value;
        self
    }
    pub fn total_pages(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total_pages = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PageDataProfileResponse> {
        Ok(PageDataProfileResponse {
            content: self
                .content
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            empty: self.empty,
            first: self.first,
            last: self.last,
            number: self.number,
            number_of_elements: self.number_of_elements,
            pageable: self.pageable,
            size: self.size,
            sort: self.sort,
            total_elements: self.total_elements,
            total_pages: self.total_pages,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<PageDataProfileResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        PageDataProfileResponse::parse(value, mode)
    }
}
impl fmt::Debug for PageDataProfileResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PageDataProfileResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for PageDataProfileResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PageDataProfileResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008710`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PageDictionaryResponse {
    #[serde(rename = "content")]
    pub content: Vec<DictionaryResponse>,
    #[serde(rename = "empty", default)]
    pub empty: Optional<bool>,
    #[serde(rename = "first", default)]
    pub first: Optional<bool>,
    #[serde(rename = "last", default)]
    pub last: Optional<bool>,
    #[serde(rename = "number", default)]
    pub number: Optional<FiniteNumber>,
    #[serde(rename = "numberOfElements", default)]
    pub number_of_elements: Optional<FiniteNumber>,
    #[serde(rename = "pageable", default)]
    pub pageable: Optional<PageableObject>,
    #[serde(rename = "size", default)]
    pub size: Optional<FiniteNumber>,
    #[serde(rename = "sort", default)]
    pub sort: Optional<SortObject>,
    #[serde(rename = "totalElements", default)]
    pub total_elements: Optional<FiniteNumber>,
    #[serde(rename = "totalPages", default)]
    pub total_pages: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PageDictionaryResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "content",
            "empty",
            "first",
            "last",
            "number",
            "numberOfElements",
            "pageable",
            "size",
            "sort",
            "totalElements",
            "totalPages",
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
        map.serialize_entry("content", &self.content)?;
        if !self.empty.is_unset() {
            map.serialize_entry("empty", &self.empty)?;
        }
        if !self.first.is_unset() {
            map.serialize_entry("first", &self.first)?;
        }
        if !self.last.is_unset() {
            map.serialize_entry("last", &self.last)?;
        }
        if !self.number.is_unset() {
            map.serialize_entry("number", &self.number)?;
        }
        if !self.number_of_elements.is_unset() {
            map.serialize_entry("numberOfElements", &self.number_of_elements)?;
        }
        if !self.pageable.is_unset() {
            map.serialize_entry("pageable", &self.pageable)?;
        }
        if !self.size.is_unset() {
            map.serialize_entry("size", &self.size)?;
        }
        if !self.sort.is_unset() {
            map.serialize_entry("sort", &self.sort)?;
        }
        if !self.total_elements.is_unset() {
            map.serialize_entry("totalElements", &self.total_elements)?;
        }
        if !self.total_pages.is_unset() {
            map.serialize_entry("totalPages", &self.total_pages)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PageDictionaryResponse {
    pub fn builder() -> PageDictionaryResponseBuilder {
        PageDictionaryResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008710";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PageDictionaryResponseBuilder {
    content: Option<Vec<DictionaryResponse>>,
    empty: Optional<bool>,
    first: Optional<bool>,
    last: Optional<bool>,
    number: Optional<FiniteNumber>,
    number_of_elements: Optional<FiniteNumber>,
    pageable: Optional<PageableObject>,
    size: Optional<FiniteNumber>,
    sort: Optional<SortObject>,
    total_elements: Optional<FiniteNumber>,
    total_pages: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl PageDictionaryResponseBuilder {
    pub fn content(mut self, value: Vec<DictionaryResponse>) -> Self {
        self.content = Some(value);
        self
    }
    pub fn empty(mut self, value: Optional<bool>) -> Self {
        self.empty = value;
        self
    }
    pub fn first(mut self, value: Optional<bool>) -> Self {
        self.first = value;
        self
    }
    pub fn last(mut self, value: Optional<bool>) -> Self {
        self.last = value;
        self
    }
    pub fn number(mut self, value: Optional<FiniteNumber>) -> Self {
        self.number = value;
        self
    }
    pub fn number_of_elements(mut self, value: Optional<FiniteNumber>) -> Self {
        self.number_of_elements = value;
        self
    }
    pub fn pageable(mut self, value: Optional<PageableObject>) -> Self {
        self.pageable = value;
        self
    }
    pub fn size(mut self, value: Optional<FiniteNumber>) -> Self {
        self.size = value;
        self
    }
    pub fn sort(mut self, value: Optional<SortObject>) -> Self {
        self.sort = value;
        self
    }
    pub fn total_elements(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total_elements = value;
        self
    }
    pub fn total_pages(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total_pages = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PageDictionaryResponse> {
        Ok(PageDictionaryResponse {
            content: self
                .content
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            empty: self.empty,
            first: self.first,
            last: self.last,
            number: self.number,
            number_of_elements: self.number_of_elements,
            pageable: self.pageable,
            size: self.size,
            sort: self.sort,
            total_elements: self.total_elements,
            total_pages: self.total_pages,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<PageDictionaryResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        PageDictionaryResponse::parse(value, mode)
    }
}
impl fmt::Debug for PageDictionaryResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PageDictionaryResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for PageDictionaryResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PageDictionaryResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008637`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ResourceModelExtension {
    #[serde(rename = "key", default)]
    pub key: Patch<String>,
    #[serde(rename = "value", default)]
    pub value: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ResourceModelExtension {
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
        if !self.key.is_unset() {
            map.serialize_entry("key", &self.key)?;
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
impl ResourceModelExtension {
    pub fn builder() -> ResourceModelExtensionBuilder {
        ResourceModelExtensionBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008637";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ResourceModelExtensionBuilder {
    key: Patch<String>,
    value: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl ResourceModelExtensionBuilder {
    pub fn key(mut self, value: Patch<String>) -> Self {
        self.key = value;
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
    pub fn build(self) -> crate::Result<ResourceModelExtension> {
        Ok(ResourceModelExtension {
            key: self.key,
            value: self.value,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ResourceModelExtension> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ResourceModelExtension::parse(value, mode)
    }
}
impl fmt::Debug for ResourceModelExtensionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ResourceModelExtensionBuilder([REDACTED])")
    }
}
impl fmt::Debug for ResourceModelExtension {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ResourceModelExtension([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008441`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RuleItemConfidenceLevel {
    Low,
    Medium,
    High,
    Unknown(String),
}
impl RuleItemConfidenceLevel {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for RuleItemConfidenceLevel {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for RuleItemConfidenceLevel {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "low" => Self::Low,
            "medium" => Self::Medium,
            "high" => Self::High,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for RuleItemConfidenceLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleItemConfidenceLevel([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008438`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RuleItemDetectionTechnique {
    Edm,
    DocumentFingerprint,
    TrainableClassifier,
    MlDocument,
    Regex,
    WeightedRegex,
    Ml,
    TitusTag,
    Wildfire,
    FileProperty,
    Dictionary,
    Pab,
    DocumentClassifier,
    Unknown(String),
}
impl RuleItemDetectionTechnique {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Edm => "edm",
            Self::DocumentFingerprint => "document_fingerprint",
            Self::TrainableClassifier => "trainable_classifier",
            Self::MlDocument => "ml_document",
            Self::Regex => "regex",
            Self::WeightedRegex => "weighted_regex",
            Self::Ml => "ml",
            Self::TitusTag => "titus_tag",
            Self::Wildfire => "wildfire",
            Self::FileProperty => "file_property",
            Self::Dictionary => "dictionary",
            Self::Pab => "pab",
            Self::DocumentClassifier => "document_classifier",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for RuleItemDetectionTechnique {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for RuleItemDetectionTechnique {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "edm" => Self::Edm,
            "document_fingerprint" => Self::DocumentFingerprint,
            "trainable_classifier" => Self::TrainableClassifier,
            "ml_document" => Self::MlDocument,
            "regex" => Self::Regex,
            "weighted_regex" => Self::WeightedRegex,
            "ml" => Self::Ml,
            "titus_tag" => Self::TitusTag,
            "wildfire" => Self::Wildfire,
            "file_property" => Self::FileProperty,
            "dictionary" => Self::Dictionary,
            "pab" => Self::Pab,
            "document_classifier" => Self::DocumentClassifier,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for RuleItemDetectionTechnique {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleItemDetectionTechnique([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008442`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RuleItemEdmMatchCriteria {
    Any,
    All,
    Unknown(String),
}
impl RuleItemEdmMatchCriteria {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Any => "any",
            Self::All => "all",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for RuleItemEdmMatchCriteria {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for RuleItemEdmMatchCriteria {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "any" => Self::Any,
            "all" => Self::All,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for RuleItemEdmMatchCriteria {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleItemEdmMatchCriteria([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008439`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RuleItemMatchType {
    Include,
    Exclude,
    Unknown(String),
}
impl RuleItemMatchType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Include => "include",
            Self::Exclude => "exclude",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for RuleItemMatchType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for RuleItemMatchType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "include" => Self::Include,
            "exclude" => Self::Exclude,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for RuleItemMatchType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleItemMatchType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008440`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RuleItemOccurrenceOperatorType {
    Any,
    LessThanEqualTo,
    MoreThanEqualTo,
    Between,
    Unknown(String),
}
impl RuleItemOccurrenceOperatorType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Any => "any",
            Self::LessThanEqualTo => "less_than_equal_to",
            Self::MoreThanEqualTo => "more_than_equal_to",
            Self::Between => "between",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for RuleItemOccurrenceOperatorType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for RuleItemOccurrenceOperatorType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "any" => Self::Any,
            "less_than_equal_to" => Self::LessThanEqualTo,
            "more_than_equal_to" => Self::MoreThanEqualTo,
            "between" => Self::Between,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for RuleItemOccurrenceOperatorType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RuleItemOccurrenceOperatorType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008076`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SourceAttributes {
    #[serde(rename = "match_any", default)]
    pub match_any: Patch<bool>,
    #[serde(rename = "user_group_ids", default)]
    pub user_group_ids: Patch<Vec<String>>,
    #[serde(rename = "user_ids", default)]
    pub user_ids: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SourceAttributes {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["match_any", "user_group_ids", "user_ids"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.match_any.is_unset() {
            map.serialize_entry("match_any", &self.match_any)?;
        }
        if !self.user_group_ids.is_unset() {
            map.serialize_entry("user_group_ids", &self.user_group_ids)?;
        }
        if !self.user_ids.is_unset() {
            map.serialize_entry("user_ids", &self.user_ids)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SourceAttributes {
    pub fn builder() -> SourceAttributesBuilder {
        SourceAttributesBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008076";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct SourceAttributesBuilder {
    match_any: Patch<bool>,
    user_group_ids: Patch<Vec<String>>,
    user_ids: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl SourceAttributesBuilder {
    pub fn match_any(mut self, value: Patch<bool>) -> Self {
        self.match_any = value;
        self
    }
    pub fn user_group_ids(mut self, value: Patch<Vec<String>>) -> Self {
        self.user_group_ids = value;
        self
    }
    pub fn user_ids(mut self, value: Patch<Vec<String>>) -> Self {
        self.user_ids = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SourceAttributes> {
        Ok(SourceAttributes {
            match_any: self.match_any,
            user_group_ids: self.user_group_ids,
            user_ids: self.user_ids,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<SourceAttributes> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        SourceAttributes::parse(value, mode)
    }
}
impl fmt::Debug for SourceAttributesBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SourceAttributesBuilder([REDACTED])")
    }
}
impl fmt::Debug for SourceAttributes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SourceAttributes([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008051`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct URLExclusion {
    #[serde(rename = "type", default)]
    pub r#type: Patch<String>,
    #[serde(rename = "url_id", default)]
    pub url_id: Patch<String>,
    #[serde(rename = "url_name", default)]
    pub url_name: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for URLExclusion {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "url_id", "url_name"];
        if self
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
        if !self.url_id.is_unset() {
            map.serialize_entry("url_id", &self.url_id)?;
        }
        if !self.url_name.is_unset() {
            map.serialize_entry("url_name", &self.url_name)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl URLExclusion {
    pub fn builder() -> URLExclusionBuilder {
        URLExclusionBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008051";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct URLExclusionBuilder {
    r#type: Patch<String>,
    url_id: Patch<String>,
    url_name: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl URLExclusionBuilder {
    pub fn r#type(mut self, value: Patch<String>) -> Self {
        self.r#type = value;
        self
    }
    pub fn url_id(mut self, value: Patch<String>) -> Self {
        self.url_id = value;
        self
    }
    pub fn url_name(mut self, value: Patch<String>) -> Self {
        self.url_name = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<URLExclusion> {
        Ok(URLExclusion {
            r#type: self.r#type,
            url_id: self.url_id,
            url_name: self.url_name,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<URLExclusion> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        URLExclusion::parse(value, mode)
    }
}
impl fmt::Debug for URLExclusionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("URLExclusionBuilder([REDACTED])")
    }
}
impl fmt::Debug for URLExclusion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("URLExclusion([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008311`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct WeightedRegex {
    #[serde(rename = "regex")]
    pub regex: String,
    #[serde(rename = "weight")]
    pub weight: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for WeightedRegex {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["regex", "weight"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("regex", &self.regex)?;
        map.serialize_entry("weight", &self.weight)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl WeightedRegex {
    pub fn builder() -> WeightedRegexBuilder {
        WeightedRegexBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008311";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct WeightedRegexBuilder {
    regex: Option<String>,
    weight: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl WeightedRegexBuilder {
    pub fn regex(mut self, value: String) -> Self {
        self.regex = Some(value);
        self
    }
    pub fn weight(mut self, value: FiniteNumber) -> Self {
        self.weight = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<WeightedRegex> {
        Ok(WeightedRegex {
            regex: self
                .regex
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            weight: self
                .weight
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<WeightedRegex> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        WeightedRegex::parse(value, mode)
    }
}
impl fmt::Debug for WeightedRegexBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WeightedRegexBuilder([REDACTED])")
    }
}
impl fmt::Debug for WeightedRegex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WeightedRegex([REDACTED])")
    }
}
