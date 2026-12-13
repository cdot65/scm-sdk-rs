//! Generated from the pinned Enterprise DLP API v1 (incidents) specification (pan.dev 5c22b41).
//! Regenerate with tools/generate_models.py; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::support::*;
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract for vendor schema `s_pan5c22_dl1_9a52a039217e9710851f8939`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DataPattern {
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "type", default)]
    pub r#type: Patch<String>,
    #[serde(rename = "technique", default)]
    pub technique: Patch<String>,
    #[serde(rename = "language", default)]
    pub language: Patch<String>,
    #[serde(rename = "category_score", default)]
    pub category_score: Patch<FiniteNumber>,
    #[serde(rename = "high_confidence_frequency", default)]
    pub high_confidence_frequency: Patch<FiniteNumber>,
    #[serde(rename = "medium_confidence_frequency", default)]
    pub medium_confidence_frequency: Patch<FiniteNumber>,
    #[serde(rename = "low_confidence_frequency", default)]
    pub low_confidence_frequency: Patch<FiniteNumber>,
    #[serde(rename = "sub_category_score", default)]
    pub sub_category_score: Patch<FiniteNumber>,
    #[serde(rename = "total_detection_frequency", default)]
    pub total_detection_frequency: Patch<FiniteNumber>,
    #[serde(rename = "total_strict_detection_frequency", default)]
    pub total_strict_detection_frequency: Patch<FiniteNumber>,
    #[serde(rename = "strict_detection_frequency", default)]
    pub strict_detection_frequency: Patch<FiniteNumber>,
    #[serde(rename = "detection_frequency", default)]
    pub detection_frequency: Patch<FiniteNumber>,
    #[serde(rename = "weighted_frequency", default)]
    pub weighted_frequency: Patch<FiniteNumber>,
    #[serde(rename = "version", default)]
    pub version: Patch<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DataPattern {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "name",
            "type",
            "technique",
            "language",
            "category_score",
            "high_confidence_frequency",
            "medium_confidence_frequency",
            "low_confidence_frequency",
            "sub_category_score",
            "total_detection_frequency",
            "total_strict_detection_frequency",
            "strict_detection_frequency",
            "detection_frequency",
            "weighted_frequency",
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
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        if !self.technique.is_unset() {
            map.serialize_entry("technique", &self.technique)?;
        }
        if !self.language.is_unset() {
            map.serialize_entry("language", &self.language)?;
        }
        if !self.category_score.is_unset() {
            map.serialize_entry("category_score", &self.category_score)?;
        }
        if !self.high_confidence_frequency.is_unset() {
            map.serialize_entry("high_confidence_frequency", &self.high_confidence_frequency)?;
        }
        if !self.medium_confidence_frequency.is_unset() {
            map.serialize_entry(
                "medium_confidence_frequency",
                &self.medium_confidence_frequency,
            )?;
        }
        if !self.low_confidence_frequency.is_unset() {
            map.serialize_entry("low_confidence_frequency", &self.low_confidence_frequency)?;
        }
        if !self.sub_category_score.is_unset() {
            map.serialize_entry("sub_category_score", &self.sub_category_score)?;
        }
        if !self.total_detection_frequency.is_unset() {
            map.serialize_entry("total_detection_frequency", &self.total_detection_frequency)?;
        }
        if !self.total_strict_detection_frequency.is_unset() {
            map.serialize_entry(
                "total_strict_detection_frequency",
                &self.total_strict_detection_frequency,
            )?;
        }
        if !self.strict_detection_frequency.is_unset() {
            map.serialize_entry(
                "strict_detection_frequency",
                &self.strict_detection_frequency,
            )?;
        }
        if !self.detection_frequency.is_unset() {
            map.serialize_entry("detection_frequency", &self.detection_frequency)?;
        }
        if !self.weighted_frequency.is_unset() {
            map.serialize_entry("weighted_frequency", &self.weighted_frequency)?;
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
impl DataPattern {
    pub fn builder() -> DataPatternBuilder {
        DataPatternBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl1_9a52a039217e9710851f8939";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DataPatternBuilder {
    id: Patch<String>,
    name: Patch<String>,
    r#type: Patch<String>,
    technique: Patch<String>,
    language: Patch<String>,
    category_score: Patch<FiniteNumber>,
    high_confidence_frequency: Patch<FiniteNumber>,
    medium_confidence_frequency: Patch<FiniteNumber>,
    low_confidence_frequency: Patch<FiniteNumber>,
    sub_category_score: Patch<FiniteNumber>,
    total_detection_frequency: Patch<FiniteNumber>,
    total_strict_detection_frequency: Patch<FiniteNumber>,
    strict_detection_frequency: Patch<FiniteNumber>,
    detection_frequency: Patch<FiniteNumber>,
    weighted_frequency: Patch<FiniteNumber>,
    version: Patch<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl DataPatternBuilder {
    pub fn id(mut self, value: Patch<String>) -> Self {
        self.id = value;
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
    pub fn technique(mut self, value: Patch<String>) -> Self {
        self.technique = value;
        self
    }
    pub fn language(mut self, value: Patch<String>) -> Self {
        self.language = value;
        self
    }
    pub fn category_score(mut self, value: Patch<FiniteNumber>) -> Self {
        self.category_score = value;
        self
    }
    pub fn high_confidence_frequency(mut self, value: Patch<FiniteNumber>) -> Self {
        self.high_confidence_frequency = value;
        self
    }
    pub fn medium_confidence_frequency(mut self, value: Patch<FiniteNumber>) -> Self {
        self.medium_confidence_frequency = value;
        self
    }
    pub fn low_confidence_frequency(mut self, value: Patch<FiniteNumber>) -> Self {
        self.low_confidence_frequency = value;
        self
    }
    pub fn sub_category_score(mut self, value: Patch<FiniteNumber>) -> Self {
        self.sub_category_score = value;
        self
    }
    pub fn total_detection_frequency(mut self, value: Patch<FiniteNumber>) -> Self {
        self.total_detection_frequency = value;
        self
    }
    pub fn total_strict_detection_frequency(mut self, value: Patch<FiniteNumber>) -> Self {
        self.total_strict_detection_frequency = value;
        self
    }
    pub fn strict_detection_frequency(mut self, value: Patch<FiniteNumber>) -> Self {
        self.strict_detection_frequency = value;
        self
    }
    pub fn detection_frequency(mut self, value: Patch<FiniteNumber>) -> Self {
        self.detection_frequency = value;
        self
    }
    pub fn weighted_frequency(mut self, value: Patch<FiniteNumber>) -> Self {
        self.weighted_frequency = value;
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
    pub fn build(self) -> crate::Result<DataPattern> {
        Ok(DataPattern {
            id: self.id,
            name: self.name,
            r#type: self.r#type,
            technique: self.technique,
            language: self.language,
            category_score: self.category_score,
            high_confidence_frequency: self.high_confidence_frequency,
            medium_confidence_frequency: self.medium_confidence_frequency,
            low_confidence_frequency: self.low_confidence_frequency,
            sub_category_score: self.sub_category_score,
            total_detection_frequency: self.total_detection_frequency,
            total_strict_detection_frequency: self.total_strict_detection_frequency,
            strict_detection_frequency: self.strict_detection_frequency,
            detection_frequency: self.detection_frequency,
            weighted_frequency: self.weighted_frequency,
            version: self.version,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<DataPattern> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DataPattern::parse(value, mode)
    }
}
impl fmt::Debug for DataPatternBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataPatternBuilder([REDACTED])")
    }
}
impl fmt::Debug for DataPattern {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataPattern([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl1_3d99f360dbdc980e776a4bfc`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DataProfile {
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "version", default)]
    pub version: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DataProfile {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "name", "version"];
        if self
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
        if !self.version.is_unset() {
            map.serialize_entry("version", &self.version)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DataProfile {
    pub fn builder() -> DataProfileBuilder {
        DataProfileBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl1_3d99f360dbdc980e776a4bfc";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DataProfileBuilder {
    id: Patch<String>,
    name: Patch<String>,
    version: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl DataProfileBuilder {
    pub fn id(mut self, value: Patch<String>) -> Self {
        self.id = value;
        self
    }
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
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
    pub fn build(self) -> crate::Result<DataProfile> {
        Ok(DataProfile {
            id: self.id,
            name: self.name,
            version: self.version,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<DataProfile> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DataProfile::parse(value, mode)
    }
}
impl fmt::Debug for DataProfileBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataProfileBuilder([REDACTED])")
    }
}
impl fmt::Debug for DataProfile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataProfile([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl1_ca05e518471049b154df49d9`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DeviceInfo {
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "ip", default)]
    pub ip: Patch<String>,
    #[serde(rename = "serial_number", default)]
    pub serial_number: Patch<String>,
    #[serde(rename = "loggedin_users", default)]
    pub loggedin_users: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DeviceInfo {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "name", "ip", "serial_number", "loggedin_users"];
        if self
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
        if !self.ip.is_unset() {
            map.serialize_entry("ip", &self.ip)?;
        }
        if !self.serial_number.is_unset() {
            map.serialize_entry("serial_number", &self.serial_number)?;
        }
        if !self.loggedin_users.is_unset() {
            map.serialize_entry("loggedin_users", &self.loggedin_users)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DeviceInfo {
    pub fn builder() -> DeviceInfoBuilder {
        DeviceInfoBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl1_ca05e518471049b154df49d9";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DeviceInfoBuilder {
    id: Patch<String>,
    name: Patch<String>,
    ip: Patch<String>,
    serial_number: Patch<String>,
    loggedin_users: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl DeviceInfoBuilder {
    pub fn id(mut self, value: Patch<String>) -> Self {
        self.id = value;
        self
    }
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn ip(mut self, value: Patch<String>) -> Self {
        self.ip = value;
        self
    }
    pub fn serial_number(mut self, value: Patch<String>) -> Self {
        self.serial_number = value;
        self
    }
    pub fn loggedin_users(mut self, value: Patch<Vec<String>>) -> Self {
        self.loggedin_users = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DeviceInfo> {
        Ok(DeviceInfo {
            id: self.id,
            name: self.name,
            ip: self.ip,
            serial_number: self.serial_number,
            loggedin_users: self.loggedin_users,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<DeviceInfo> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DeviceInfo::parse(value, mode)
    }
}
impl fmt::Debug for DeviceInfoBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceInfoBuilder([REDACTED])")
    }
}
impl fmt::Debug for DeviceInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceInfo([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl1_3b47cd41a4e72054df7ffbb3`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct EndpointOsInfo {
    #[serde(rename = "dlp_client_version", default)]
    pub dlp_client_version: Patch<String>,
    #[serde(rename = "gp_version", default)]
    pub gp_version: Patch<String>,
    #[serde(rename = "os_type", default)]
    pub os_type: Patch<String>,
    #[serde(rename = "os_version", default)]
    pub os_version: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for EndpointOsInfo {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["dlp_client_version", "gp_version", "os_type", "os_version"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.dlp_client_version.is_unset() {
            map.serialize_entry("dlp_client_version", &self.dlp_client_version)?;
        }
        if !self.gp_version.is_unset() {
            map.serialize_entry("gp_version", &self.gp_version)?;
        }
        if !self.os_type.is_unset() {
            map.serialize_entry("os_type", &self.os_type)?;
        }
        if !self.os_version.is_unset() {
            map.serialize_entry("os_version", &self.os_version)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl EndpointOsInfo {
    pub fn builder() -> EndpointOsInfoBuilder {
        EndpointOsInfoBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl1_3b47cd41a4e72054df7ffbb3";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct EndpointOsInfoBuilder {
    dlp_client_version: Patch<String>,
    gp_version: Patch<String>,
    os_type: Patch<String>,
    os_version: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl EndpointOsInfoBuilder {
    pub fn dlp_client_version(mut self, value: Patch<String>) -> Self {
        self.dlp_client_version = value;
        self
    }
    pub fn gp_version(mut self, value: Patch<String>) -> Self {
        self.gp_version = value;
        self
    }
    pub fn os_type(mut self, value: Patch<String>) -> Self {
        self.os_type = value;
        self
    }
    pub fn os_version(mut self, value: Patch<String>) -> Self {
        self.os_version = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<EndpointOsInfo> {
        Ok(EndpointOsInfo {
            dlp_client_version: self.dlp_client_version,
            gp_version: self.gp_version,
            os_type: self.os_type,
            os_version: self.os_version,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<EndpointOsInfo> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        EndpointOsInfo::parse(value, mode)
    }
}
impl fmt::Debug for EndpointOsInfoBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EndpointOsInfoBuilder([REDACTED])")
    }
}
impl fmt::Debug for EndpointOsInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EndpointOsInfo([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl1_0d776e208b9d154882a87725`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ErrorInfo {
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "error_message", default)]
    pub error_message: Patch<String>,
    #[serde(rename = "error_code", default)]
    pub error_code: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ErrorInfo {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "error_message", "error_code"];
        if self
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
        if !self.error_message.is_unset() {
            map.serialize_entry("error_message", &self.error_message)?;
        }
        if !self.error_code.is_unset() {
            map.serialize_entry("error_code", &self.error_code)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ErrorInfo {
    pub fn builder() -> ErrorInfoBuilder {
        ErrorInfoBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl1_0d776e208b9d154882a87725";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ErrorInfoBuilder {
    id: Patch<String>,
    error_message: Patch<String>,
    error_code: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl ErrorInfoBuilder {
    pub fn id(mut self, value: Patch<String>) -> Self {
        self.id = value;
        self
    }
    pub fn error_message(mut self, value: Patch<String>) -> Self {
        self.error_message = value;
        self
    }
    pub fn error_code(mut self, value: Patch<String>) -> Self {
        self.error_code = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ErrorInfo> {
        Ok(ErrorInfo {
            id: self.id,
            error_message: self.error_message,
            error_code: self.error_code,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ErrorInfo> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ErrorInfo::parse(value, mode)
    }
}
impl fmt::Debug for ErrorInfoBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ErrorInfoBuilder([REDACTED])")
    }
}
impl fmt::Debug for ErrorInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ErrorInfo([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl1_0feb32c0df91ae8f386da031`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ExceptionRuleEntity {
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "data_profile_id", default)]
    pub data_profile_id: Patch<String>,
    #[serde(rename = "source_user", default)]
    pub source_user: Patch<String>,
    #[serde(rename = "source_group", default)]
    pub source_group: Patch<String>,
    #[serde(rename = "destination_app", default)]
    pub destination_app: Patch<String>,
    #[serde(rename = "destination_url", default)]
    pub destination_url: Patch<String>,
    #[serde(rename = "log_severity", default)]
    pub log_severity: Patch<String>,
    #[serde(rename = "action", default)]
    pub action: Patch<String>,
    #[serde(rename = "version", default)]
    pub version: Patch<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ExceptionRuleEntity {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "data_profile_id",
            "source_user",
            "source_group",
            "destination_app",
            "destination_url",
            "log_severity",
            "action",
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
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        if !self.data_profile_id.is_unset() {
            map.serialize_entry("data_profile_id", &self.data_profile_id)?;
        }
        if !self.source_user.is_unset() {
            map.serialize_entry("source_user", &self.source_user)?;
        }
        if !self.source_group.is_unset() {
            map.serialize_entry("source_group", &self.source_group)?;
        }
        if !self.destination_app.is_unset() {
            map.serialize_entry("destination_app", &self.destination_app)?;
        }
        if !self.destination_url.is_unset() {
            map.serialize_entry("destination_url", &self.destination_url)?;
        }
        if !self.log_severity.is_unset() {
            map.serialize_entry("log_severity", &self.log_severity)?;
        }
        if !self.action.is_unset() {
            map.serialize_entry("action", &self.action)?;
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
impl ExceptionRuleEntity {
    pub fn builder() -> ExceptionRuleEntityBuilder {
        ExceptionRuleEntityBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl1_0feb32c0df91ae8f386da031";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ExceptionRuleEntityBuilder {
    id: Patch<String>,
    data_profile_id: Patch<String>,
    source_user: Patch<String>,
    source_group: Patch<String>,
    destination_app: Patch<String>,
    destination_url: Patch<String>,
    log_severity: Patch<String>,
    action: Patch<String>,
    version: Patch<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl ExceptionRuleEntityBuilder {
    pub fn id(mut self, value: Patch<String>) -> Self {
        self.id = value;
        self
    }
    pub fn data_profile_id(mut self, value: Patch<String>) -> Self {
        self.data_profile_id = value;
        self
    }
    pub fn source_user(mut self, value: Patch<String>) -> Self {
        self.source_user = value;
        self
    }
    pub fn source_group(mut self, value: Patch<String>) -> Self {
        self.source_group = value;
        self
    }
    pub fn destination_app(mut self, value: Patch<String>) -> Self {
        self.destination_app = value;
        self
    }
    pub fn destination_url(mut self, value: Patch<String>) -> Self {
        self.destination_url = value;
        self
    }
    pub fn log_severity(mut self, value: Patch<String>) -> Self {
        self.log_severity = value;
        self
    }
    pub fn action(mut self, value: Patch<String>) -> Self {
        self.action = value;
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
    pub fn build(self) -> crate::Result<ExceptionRuleEntity> {
        Ok(ExceptionRuleEntity {
            id: self.id,
            data_profile_id: self.data_profile_id,
            source_user: self.source_user,
            source_group: self.source_group,
            destination_app: self.destination_app,
            destination_url: self.destination_url,
            log_severity: self.log_severity,
            action: self.action,
            version: self.version,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ExceptionRuleEntity> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ExceptionRuleEntity::parse(value, mode)
    }
}
impl fmt::Debug for ExceptionRuleEntityBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ExceptionRuleEntityBuilder([REDACTED])")
    }
}
impl fmt::Debug for ExceptionRuleEntity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ExceptionRuleEntity([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl1_5544e45aba28f1480d722cb0`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ExposureDetails {
    #[serde(rename = "is_exposed_by_parent_folder", default)]
    pub is_exposed_by_parent_folder: Patch<bool>,
    #[serde(rename = "is_public_url", default)]
    pub is_public_url: Patch<bool>,
    #[serde(rename = "is_shared_url", default)]
    pub is_shared_url: Patch<bool>,
    #[serde(rename = "is_sign_in_required", default)]
    pub is_sign_in_required: Patch<bool>,
    #[serde(rename = "cloud_url", default)]
    pub cloud_url: Patch<String>,
    #[serde(rename = "public_url", default)]
    pub public_url: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ExposureDetails {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "is_exposed_by_parent_folder",
            "is_public_url",
            "is_shared_url",
            "is_sign_in_required",
            "cloud_url",
            "public_url",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.is_exposed_by_parent_folder.is_unset() {
            map.serialize_entry(
                "is_exposed_by_parent_folder",
                &self.is_exposed_by_parent_folder,
            )?;
        }
        if !self.is_public_url.is_unset() {
            map.serialize_entry("is_public_url", &self.is_public_url)?;
        }
        if !self.is_shared_url.is_unset() {
            map.serialize_entry("is_shared_url", &self.is_shared_url)?;
        }
        if !self.is_sign_in_required.is_unset() {
            map.serialize_entry("is_sign_in_required", &self.is_sign_in_required)?;
        }
        if !self.cloud_url.is_unset() {
            map.serialize_entry("cloud_url", &self.cloud_url)?;
        }
        if !self.public_url.is_unset() {
            map.serialize_entry("public_url", &self.public_url)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ExposureDetails {
    pub fn builder() -> ExposureDetailsBuilder {
        ExposureDetailsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl1_5544e45aba28f1480d722cb0";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ExposureDetailsBuilder {
    is_exposed_by_parent_folder: Patch<bool>,
    is_public_url: Patch<bool>,
    is_shared_url: Patch<bool>,
    is_sign_in_required: Patch<bool>,
    cloud_url: Patch<String>,
    public_url: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl ExposureDetailsBuilder {
    pub fn is_exposed_by_parent_folder(mut self, value: Patch<bool>) -> Self {
        self.is_exposed_by_parent_folder = value;
        self
    }
    pub fn is_public_url(mut self, value: Patch<bool>) -> Self {
        self.is_public_url = value;
        self
    }
    pub fn is_shared_url(mut self, value: Patch<bool>) -> Self {
        self.is_shared_url = value;
        self
    }
    pub fn is_sign_in_required(mut self, value: Patch<bool>) -> Self {
        self.is_sign_in_required = value;
        self
    }
    pub fn cloud_url(mut self, value: Patch<String>) -> Self {
        self.cloud_url = value;
        self
    }
    pub fn public_url(mut self, value: Patch<String>) -> Self {
        self.public_url = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ExposureDetails> {
        Ok(ExposureDetails {
            is_exposed_by_parent_folder: self.is_exposed_by_parent_folder,
            is_public_url: self.is_public_url,
            is_shared_url: self.is_shared_url,
            is_sign_in_required: self.is_sign_in_required,
            cloud_url: self.cloud_url,
            public_url: self.public_url,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ExposureDetails> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ExposureDetails::parse(value, mode)
    }
}
impl fmt::Debug for ExposureDetailsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ExposureDetailsBuilder([REDACTED])")
    }
}
impl fmt::Debug for ExposureDetails {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ExposureDetails([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl1_fb838b51499f87f7e0d0460c`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IncidentDetailEntity {
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "tsg_id", default)]
    pub tsg_id: Patch<String>,
    #[serde(rename = "control_point", default)]
    pub control_point: Patch<String>,
    #[serde(rename = "created_date", default)]
    pub created_date: Patch<FiniteNumber>,
    #[serde(rename = "modified_date", default)]
    pub modified_date: Patch<FiniteNumber>,
    #[serde(rename = "status", default)]
    pub status: Patch<String>,
    #[serde(rename = "notes", default)]
    pub notes: Patch<String>,
    #[serde(rename = "severity", default)]
    pub severity: Patch<String>,
    #[serde(rename = "category", default)]
    pub category: Patch<String>,
    #[serde(rename = "direction", default)]
    pub direction: Patch<String>,
    #[serde(rename = "report_id", default)]
    pub report_id: Patch<String>,
    #[serde(rename = "report_date", default)]
    pub report_date: Patch<FiniteNumber>,
    #[serde(rename = "resolved_by", default)]
    pub resolved_by: Patch<String>,
    #[serde(rename = "source", default)]
    pub source: Patch<String>,
    #[serde(rename = "destination", default)]
    pub destination: Patch<String>,
    #[serde(rename = "url", default)]
    pub url: Patch<String>,
    #[serde(rename = "priority", default)]
    pub priority: Patch<FiniteNumber>,
    #[serde(rename = "action", default)]
    pub action: Patch<String>,
    #[serde(rename = "asset_id", default)]
    pub asset_id: Patch<String>,
    #[serde(rename = "asset_name", default)]
    pub asset_name: Patch<String>,
    #[serde(rename = "asset_hash", default)]
    pub asset_hash: Patch<String>,
    #[serde(rename = "asset_size", default)]
    pub asset_size: Patch<String>,
    #[serde(rename = "tag", default)]
    pub tag: Patch<String>,
    #[serde(rename = "asset_risk", default)]
    pub asset_risk: Patch<FiniteNumber>,
    #[serde(rename = "assigned_to", default)]
    pub assigned_to: Patch<String>,
    #[serde(rename = "assignee_name", default)]
    pub assignee_name: Patch<String>,
    #[serde(rename = "assignee_email", default)]
    pub assignee_email: Patch<String>,
    #[serde(rename = "app_id", default)]
    pub app_id: Patch<String>,
    #[serde(rename = "app_type", default)]
    pub app_type: Patch<String>,
    #[serde(rename = "app_name", default)]
    pub app_name: Patch<String>,
    #[serde(rename = "app_instance_id", default)]
    pub app_instance_id: Patch<String>,
    #[serde(rename = "app_tags", default)]
    pub app_tags: Patch<Vec<String>>,
    #[serde(rename = "data_profiles", default)]
    pub data_profiles: Patch<Vec<DataProfile>>,
    #[serde(rename = "data_patterns", default)]
    pub data_patterns: Patch<Vec<DataPattern>>,
    #[serde(rename = "peripheral_info", default)]
    pub peripheral_info: Patch<PeripheralInfo>,
    #[serde(rename = "policy", default)]
    pub policy: Patch<Policy>,
    #[serde(rename = "device_info", default)]
    pub device_info: Patch<Vec<DeviceInfo>>,
    #[serde(rename = "reason_for_action", default)]
    pub reason_for_action: Patch<String>,
    #[serde(rename = "endpoint_os_info", default)]
    pub endpoint_os_info: Patch<EndpointOsInfo>,
    #[serde(rename = "user_id", default)]
    pub user_id: Patch<String>,
    #[serde(rename = "user_email", default)]
    pub user_email: Patch<String>,
    #[serde(rename = "user_name", default)]
    pub user_name: Patch<String>,
    #[serde(rename = "user_location", default)]
    pub user_location: Patch<String>,
    #[serde(rename = "user_department", default)]
    pub user_department: Patch<String>,
    #[serde(rename = "user_manager", default)]
    pub user_manager: Patch<String>,
    #[serde(rename = "exposure", default)]
    pub exposure: Patch<String>,
    #[serde(rename = "exposure_details", default)]
    pub exposure_details: Patch<ExposureDetails>,
    #[serde(rename = "exception_rule_results", default)]
    pub exception_rule_results: Patch<Vec<ExceptionRuleEntity>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IncidentDetailEntity {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "tsg_id",
            "control_point",
            "created_date",
            "modified_date",
            "status",
            "notes",
            "severity",
            "category",
            "direction",
            "report_id",
            "report_date",
            "resolved_by",
            "source",
            "destination",
            "url",
            "priority",
            "action",
            "asset_id",
            "asset_name",
            "asset_hash",
            "asset_size",
            "tag",
            "asset_risk",
            "assigned_to",
            "assignee_name",
            "assignee_email",
            "app_id",
            "app_type",
            "app_name",
            "app_instance_id",
            "app_tags",
            "data_profiles",
            "data_patterns",
            "peripheral_info",
            "policy",
            "device_info",
            "reason_for_action",
            "endpoint_os_info",
            "user_id",
            "user_email",
            "user_name",
            "user_location",
            "user_department",
            "user_manager",
            "exposure",
            "exposure_details",
            "exception_rule_results",
        ];
        if self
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
        if !self.tsg_id.is_unset() {
            map.serialize_entry("tsg_id", &self.tsg_id)?;
        }
        if !self.control_point.is_unset() {
            map.serialize_entry("control_point", &self.control_point)?;
        }
        if !self.created_date.is_unset() {
            map.serialize_entry("created_date", &self.created_date)?;
        }
        if !self.modified_date.is_unset() {
            map.serialize_entry("modified_date", &self.modified_date)?;
        }
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        if !self.notes.is_unset() {
            map.serialize_entry("notes", &self.notes)?;
        }
        if !self.severity.is_unset() {
            map.serialize_entry("severity", &self.severity)?;
        }
        if !self.category.is_unset() {
            map.serialize_entry("category", &self.category)?;
        }
        if !self.direction.is_unset() {
            map.serialize_entry("direction", &self.direction)?;
        }
        if !self.report_id.is_unset() {
            map.serialize_entry("report_id", &self.report_id)?;
        }
        if !self.report_date.is_unset() {
            map.serialize_entry("report_date", &self.report_date)?;
        }
        if !self.resolved_by.is_unset() {
            map.serialize_entry("resolved_by", &self.resolved_by)?;
        }
        if !self.source.is_unset() {
            map.serialize_entry("source", &self.source)?;
        }
        if !self.destination.is_unset() {
            map.serialize_entry("destination", &self.destination)?;
        }
        if !self.url.is_unset() {
            map.serialize_entry("url", &self.url)?;
        }
        if !self.priority.is_unset() {
            map.serialize_entry("priority", &self.priority)?;
        }
        if !self.action.is_unset() {
            map.serialize_entry("action", &self.action)?;
        }
        if !self.asset_id.is_unset() {
            map.serialize_entry("asset_id", &self.asset_id)?;
        }
        if !self.asset_name.is_unset() {
            map.serialize_entry("asset_name", &self.asset_name)?;
        }
        if !self.asset_hash.is_unset() {
            map.serialize_entry("asset_hash", &self.asset_hash)?;
        }
        if !self.asset_size.is_unset() {
            map.serialize_entry("asset_size", &self.asset_size)?;
        }
        if !self.tag.is_unset() {
            map.serialize_entry("tag", &self.tag)?;
        }
        if !self.asset_risk.is_unset() {
            map.serialize_entry("asset_risk", &self.asset_risk)?;
        }
        if !self.assigned_to.is_unset() {
            map.serialize_entry("assigned_to", &self.assigned_to)?;
        }
        if !self.assignee_name.is_unset() {
            map.serialize_entry("assignee_name", &self.assignee_name)?;
        }
        if !self.assignee_email.is_unset() {
            map.serialize_entry("assignee_email", &self.assignee_email)?;
        }
        if !self.app_id.is_unset() {
            map.serialize_entry("app_id", &self.app_id)?;
        }
        if !self.app_type.is_unset() {
            map.serialize_entry("app_type", &self.app_type)?;
        }
        if !self.app_name.is_unset() {
            map.serialize_entry("app_name", &self.app_name)?;
        }
        if !self.app_instance_id.is_unset() {
            map.serialize_entry("app_instance_id", &self.app_instance_id)?;
        }
        if !self.app_tags.is_unset() {
            map.serialize_entry("app_tags", &self.app_tags)?;
        }
        if !self.data_profiles.is_unset() {
            map.serialize_entry("data_profiles", &self.data_profiles)?;
        }
        if !self.data_patterns.is_unset() {
            map.serialize_entry("data_patterns", &self.data_patterns)?;
        }
        if !self.peripheral_info.is_unset() {
            map.serialize_entry("peripheral_info", &self.peripheral_info)?;
        }
        if !self.policy.is_unset() {
            map.serialize_entry("policy", &self.policy)?;
        }
        if !self.device_info.is_unset() {
            map.serialize_entry("device_info", &self.device_info)?;
        }
        if !self.reason_for_action.is_unset() {
            map.serialize_entry("reason_for_action", &self.reason_for_action)?;
        }
        if !self.endpoint_os_info.is_unset() {
            map.serialize_entry("endpoint_os_info", &self.endpoint_os_info)?;
        }
        if !self.user_id.is_unset() {
            map.serialize_entry("user_id", &self.user_id)?;
        }
        if !self.user_email.is_unset() {
            map.serialize_entry("user_email", &self.user_email)?;
        }
        if !self.user_name.is_unset() {
            map.serialize_entry("user_name", &self.user_name)?;
        }
        if !self.user_location.is_unset() {
            map.serialize_entry("user_location", &self.user_location)?;
        }
        if !self.user_department.is_unset() {
            map.serialize_entry("user_department", &self.user_department)?;
        }
        if !self.user_manager.is_unset() {
            map.serialize_entry("user_manager", &self.user_manager)?;
        }
        if !self.exposure.is_unset() {
            map.serialize_entry("exposure", &self.exposure)?;
        }
        if !self.exposure_details.is_unset() {
            map.serialize_entry("exposure_details", &self.exposure_details)?;
        }
        if !self.exception_rule_results.is_unset() {
            map.serialize_entry("exception_rule_results", &self.exception_rule_results)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IncidentDetailEntity {
    pub fn builder() -> IncidentDetailEntityBuilder {
        IncidentDetailEntityBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl1_fb838b51499f87f7e0d0460c";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct IncidentDetailEntityBuilder {
    id: Patch<String>,
    tsg_id: Patch<String>,
    control_point: Patch<String>,
    created_date: Patch<FiniteNumber>,
    modified_date: Patch<FiniteNumber>,
    status: Patch<String>,
    notes: Patch<String>,
    severity: Patch<String>,
    category: Patch<String>,
    direction: Patch<String>,
    report_id: Patch<String>,
    report_date: Patch<FiniteNumber>,
    resolved_by: Patch<String>,
    source: Patch<String>,
    destination: Patch<String>,
    url: Patch<String>,
    priority: Patch<FiniteNumber>,
    action: Patch<String>,
    asset_id: Patch<String>,
    asset_name: Patch<String>,
    asset_hash: Patch<String>,
    asset_size: Patch<String>,
    tag: Patch<String>,
    asset_risk: Patch<FiniteNumber>,
    assigned_to: Patch<String>,
    assignee_name: Patch<String>,
    assignee_email: Patch<String>,
    app_id: Patch<String>,
    app_type: Patch<String>,
    app_name: Patch<String>,
    app_instance_id: Patch<String>,
    app_tags: Patch<Vec<String>>,
    data_profiles: Patch<Vec<DataProfile>>,
    data_patterns: Patch<Vec<DataPattern>>,
    peripheral_info: Patch<PeripheralInfo>,
    policy: Patch<Policy>,
    device_info: Patch<Vec<DeviceInfo>>,
    reason_for_action: Patch<String>,
    endpoint_os_info: Patch<EndpointOsInfo>,
    user_id: Patch<String>,
    user_email: Patch<String>,
    user_name: Patch<String>,
    user_location: Patch<String>,
    user_department: Patch<String>,
    user_manager: Patch<String>,
    exposure: Patch<String>,
    exposure_details: Patch<ExposureDetails>,
    exception_rule_results: Patch<Vec<ExceptionRuleEntity>>,
    extensions: Extensions<JsonValue>,
}
impl IncidentDetailEntityBuilder {
    pub fn id(mut self, value: Patch<String>) -> Self {
        self.id = value;
        self
    }
    pub fn tsg_id(mut self, value: Patch<String>) -> Self {
        self.tsg_id = value;
        self
    }
    pub fn control_point(mut self, value: Patch<String>) -> Self {
        self.control_point = value;
        self
    }
    pub fn created_date(mut self, value: Patch<FiniteNumber>) -> Self {
        self.created_date = value;
        self
    }
    pub fn modified_date(mut self, value: Patch<FiniteNumber>) -> Self {
        self.modified_date = value;
        self
    }
    pub fn status(mut self, value: Patch<String>) -> Self {
        self.status = value;
        self
    }
    pub fn notes(mut self, value: Patch<String>) -> Self {
        self.notes = value;
        self
    }
    pub fn severity(mut self, value: Patch<String>) -> Self {
        self.severity = value;
        self
    }
    pub fn category(mut self, value: Patch<String>) -> Self {
        self.category = value;
        self
    }
    pub fn direction(mut self, value: Patch<String>) -> Self {
        self.direction = value;
        self
    }
    pub fn report_id(mut self, value: Patch<String>) -> Self {
        self.report_id = value;
        self
    }
    pub fn report_date(mut self, value: Patch<FiniteNumber>) -> Self {
        self.report_date = value;
        self
    }
    pub fn resolved_by(mut self, value: Patch<String>) -> Self {
        self.resolved_by = value;
        self
    }
    pub fn source(mut self, value: Patch<String>) -> Self {
        self.source = value;
        self
    }
    pub fn destination(mut self, value: Patch<String>) -> Self {
        self.destination = value;
        self
    }
    pub fn url(mut self, value: Patch<String>) -> Self {
        self.url = value;
        self
    }
    pub fn priority(mut self, value: Patch<FiniteNumber>) -> Self {
        self.priority = value;
        self
    }
    pub fn action(mut self, value: Patch<String>) -> Self {
        self.action = value;
        self
    }
    pub fn asset_id(mut self, value: Patch<String>) -> Self {
        self.asset_id = value;
        self
    }
    pub fn asset_name(mut self, value: Patch<String>) -> Self {
        self.asset_name = value;
        self
    }
    pub fn asset_hash(mut self, value: Patch<String>) -> Self {
        self.asset_hash = value;
        self
    }
    pub fn asset_size(mut self, value: Patch<String>) -> Self {
        self.asset_size = value;
        self
    }
    pub fn tag(mut self, value: Patch<String>) -> Self {
        self.tag = value;
        self
    }
    pub fn asset_risk(mut self, value: Patch<FiniteNumber>) -> Self {
        self.asset_risk = value;
        self
    }
    pub fn assigned_to(mut self, value: Patch<String>) -> Self {
        self.assigned_to = value;
        self
    }
    pub fn assignee_name(mut self, value: Patch<String>) -> Self {
        self.assignee_name = value;
        self
    }
    pub fn assignee_email(mut self, value: Patch<String>) -> Self {
        self.assignee_email = value;
        self
    }
    pub fn app_id(mut self, value: Patch<String>) -> Self {
        self.app_id = value;
        self
    }
    pub fn app_type(mut self, value: Patch<String>) -> Self {
        self.app_type = value;
        self
    }
    pub fn app_name(mut self, value: Patch<String>) -> Self {
        self.app_name = value;
        self
    }
    pub fn app_instance_id(mut self, value: Patch<String>) -> Self {
        self.app_instance_id = value;
        self
    }
    pub fn app_tags(mut self, value: Patch<Vec<String>>) -> Self {
        self.app_tags = value;
        self
    }
    pub fn data_profiles(mut self, value: Patch<Vec<DataProfile>>) -> Self {
        self.data_profiles = value;
        self
    }
    pub fn data_patterns(mut self, value: Patch<Vec<DataPattern>>) -> Self {
        self.data_patterns = value;
        self
    }
    pub fn peripheral_info(mut self, value: Patch<PeripheralInfo>) -> Self {
        self.peripheral_info = value;
        self
    }
    pub fn policy(mut self, value: Patch<Policy>) -> Self {
        self.policy = value;
        self
    }
    pub fn device_info(mut self, value: Patch<Vec<DeviceInfo>>) -> Self {
        self.device_info = value;
        self
    }
    pub fn reason_for_action(mut self, value: Patch<String>) -> Self {
        self.reason_for_action = value;
        self
    }
    pub fn endpoint_os_info(mut self, value: Patch<EndpointOsInfo>) -> Self {
        self.endpoint_os_info = value;
        self
    }
    pub fn user_id(mut self, value: Patch<String>) -> Self {
        self.user_id = value;
        self
    }
    pub fn user_email(mut self, value: Patch<String>) -> Self {
        self.user_email = value;
        self
    }
    pub fn user_name(mut self, value: Patch<String>) -> Self {
        self.user_name = value;
        self
    }
    pub fn user_location(mut self, value: Patch<String>) -> Self {
        self.user_location = value;
        self
    }
    pub fn user_department(mut self, value: Patch<String>) -> Self {
        self.user_department = value;
        self
    }
    pub fn user_manager(mut self, value: Patch<String>) -> Self {
        self.user_manager = value;
        self
    }
    pub fn exposure(mut self, value: Patch<String>) -> Self {
        self.exposure = value;
        self
    }
    pub fn exposure_details(mut self, value: Patch<ExposureDetails>) -> Self {
        self.exposure_details = value;
        self
    }
    pub fn exception_rule_results(mut self, value: Patch<Vec<ExceptionRuleEntity>>) -> Self {
        self.exception_rule_results = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IncidentDetailEntity> {
        Ok(IncidentDetailEntity {
            id: self.id,
            tsg_id: self.tsg_id,
            control_point: self.control_point,
            created_date: self.created_date,
            modified_date: self.modified_date,
            status: self.status,
            notes: self.notes,
            severity: self.severity,
            category: self.category,
            direction: self.direction,
            report_id: self.report_id,
            report_date: self.report_date,
            resolved_by: self.resolved_by,
            source: self.source,
            destination: self.destination,
            url: self.url,
            priority: self.priority,
            action: self.action,
            asset_id: self.asset_id,
            asset_name: self.asset_name,
            asset_hash: self.asset_hash,
            asset_size: self.asset_size,
            tag: self.tag,
            asset_risk: self.asset_risk,
            assigned_to: self.assigned_to,
            assignee_name: self.assignee_name,
            assignee_email: self.assignee_email,
            app_id: self.app_id,
            app_type: self.app_type,
            app_name: self.app_name,
            app_instance_id: self.app_instance_id,
            app_tags: self.app_tags,
            data_profiles: self.data_profiles,
            data_patterns: self.data_patterns,
            peripheral_info: self.peripheral_info,
            policy: self.policy,
            device_info: self.device_info,
            reason_for_action: self.reason_for_action,
            endpoint_os_info: self.endpoint_os_info,
            user_id: self.user_id,
            user_email: self.user_email,
            user_name: self.user_name,
            user_location: self.user_location,
            user_department: self.user_department,
            user_manager: self.user_manager,
            exposure: self.exposure,
            exposure_details: self.exposure_details,
            exception_rule_results: self.exception_rule_results,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<IncidentDetailEntity> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        IncidentDetailEntity::parse(value, mode)
    }
}
impl fmt::Debug for IncidentDetailEntityBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentDetailEntityBuilder([REDACTED])")
    }
}
impl fmt::Debug for IncidentDetailEntity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentDetailEntity([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl1_942e4457c1b312c881708dc8`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IncidentDetailResponse {
    #[serde(rename = "rows", default)]
    pub rows: Patch<Vec<IncidentDetailEntity>>,
    #[serde(rename = "status", default)]
    pub status: Patch<IncidentDetailResponseStatus>,
    #[serde(rename = "status_description", default)]
    pub status_description: Patch<String>,
    #[serde(rename = "query_token", default)]
    pub query_token: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IncidentDetailResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["rows", "status", "status_description", "query_token"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.rows.is_unset() {
            map.serialize_entry("rows", &self.rows)?;
        }
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        if !self.status_description.is_unset() {
            map.serialize_entry("status_description", &self.status_description)?;
        }
        if !self.query_token.is_unset() {
            map.serialize_entry("query_token", &self.query_token)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IncidentDetailResponse {
    pub fn builder() -> IncidentDetailResponseBuilder {
        IncidentDetailResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl1_942e4457c1b312c881708dc8";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct IncidentDetailResponseBuilder {
    rows: Patch<Vec<IncidentDetailEntity>>,
    status: Patch<IncidentDetailResponseStatus>,
    status_description: Patch<String>,
    query_token: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl IncidentDetailResponseBuilder {
    pub fn rows(mut self, value: Patch<Vec<IncidentDetailEntity>>) -> Self {
        self.rows = value;
        self
    }
    pub fn status(mut self, value: Patch<IncidentDetailResponseStatus>) -> Self {
        self.status = value;
        self
    }
    pub fn status_description(mut self, value: Patch<String>) -> Self {
        self.status_description = value;
        self
    }
    pub fn query_token(mut self, value: Patch<String>) -> Self {
        self.query_token = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IncidentDetailResponse> {
        Ok(IncidentDetailResponse {
            rows: self.rows,
            status: self.status,
            status_description: self.status_description,
            query_token: self.query_token,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<IncidentDetailResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        IncidentDetailResponse::parse(value, mode)
    }
}
impl fmt::Debug for IncidentDetailResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentDetailResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for IncidentDetailResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentDetailResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl1_42f8ca2aa890e7747d692172`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum IncidentDetailResponseStatus {
    READY,
    PENDING,
    Unknown(String),
}
impl IncidentDetailResponseStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::READY => "READY",
            Self::PENDING => "PENDING",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for IncidentDetailResponseStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for IncidentDetailResponseStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "READY" => Self::READY,
            "PENDING" => Self::PENDING,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for IncidentDetailResponseStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentDetailResponseStatus([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl1_520600aa06d02213b08f9508`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IncidentInventoryEntity {
    #[serde(rename = "action", default)]
    pub action: Patch<String>,
    #[serde(rename = "asset_name", default)]
    pub asset_name: Patch<String>,
    #[serde(rename = "assignee_email", default)]
    pub assignee_email: Patch<String>,
    #[serde(rename = "assignee_id", default)]
    pub assignee_id: Patch<String>,
    #[serde(rename = "assignee_name", default)]
    pub assignee_name: Patch<String>,
    #[serde(rename = "control_point", default)]
    pub control_point: Patch<String>,
    #[serde(rename = "created_date", default)]
    pub created_date: Patch<FiniteNumber>,
    #[serde(rename = "data_profile_id", default)]
    pub data_profile_id: Patch<String>,
    #[serde(rename = "destination", default)]
    pub destination: Patch<String>,
    #[serde(rename = "incident_id", default)]
    pub incident_id: Patch<String>,
    #[serde(rename = "modified_date", default)]
    pub modified_date: Patch<FiniteNumber>,
    #[serde(rename = "notes", default)]
    pub notes: Patch<String>,
    #[serde(rename = "peripheral_name", default)]
    pub peripheral_name: Patch<String>,
    #[serde(rename = "peripheral_type", default)]
    pub peripheral_type: Patch<String>,
    #[serde(rename = "policy_type", default)]
    pub policy_type: Patch<String>,
    #[serde(rename = "priority", default)]
    pub priority: Patch<FiniteNumber>,
    #[serde(rename = "report_id", default)]
    pub report_id: Patch<String>,
    #[serde(rename = "resolved_by", default)]
    pub resolved_by: Patch<String>,
    #[serde(rename = "severity", default)]
    pub severity: Patch<String>,
    #[serde(rename = "source", default)]
    pub source: Patch<String>,
    #[serde(rename = "source_region", default)]
    pub source_region: Patch<String>,
    #[serde(rename = "status", default)]
    pub status: Patch<String>,
    #[serde(rename = "sub_policy_type", default)]
    pub sub_policy_type: Patch<String>,
    #[serde(rename = "tag", default)]
    pub tag: Patch<String>,
    #[serde(rename = "url_domain", default)]
    pub url_domain: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IncidentInventoryEntity {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "action",
            "asset_name",
            "assignee_email",
            "assignee_id",
            "assignee_name",
            "control_point",
            "created_date",
            "data_profile_id",
            "destination",
            "incident_id",
            "modified_date",
            "notes",
            "peripheral_name",
            "peripheral_type",
            "policy_type",
            "priority",
            "report_id",
            "resolved_by",
            "severity",
            "source",
            "source_region",
            "status",
            "sub_policy_type",
            "tag",
            "url_domain",
        ];
        if self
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
        if !self.asset_name.is_unset() {
            map.serialize_entry("asset_name", &self.asset_name)?;
        }
        if !self.assignee_email.is_unset() {
            map.serialize_entry("assignee_email", &self.assignee_email)?;
        }
        if !self.assignee_id.is_unset() {
            map.serialize_entry("assignee_id", &self.assignee_id)?;
        }
        if !self.assignee_name.is_unset() {
            map.serialize_entry("assignee_name", &self.assignee_name)?;
        }
        if !self.control_point.is_unset() {
            map.serialize_entry("control_point", &self.control_point)?;
        }
        if !self.created_date.is_unset() {
            map.serialize_entry("created_date", &self.created_date)?;
        }
        if !self.data_profile_id.is_unset() {
            map.serialize_entry("data_profile_id", &self.data_profile_id)?;
        }
        if !self.destination.is_unset() {
            map.serialize_entry("destination", &self.destination)?;
        }
        if !self.incident_id.is_unset() {
            map.serialize_entry("incident_id", &self.incident_id)?;
        }
        if !self.modified_date.is_unset() {
            map.serialize_entry("modified_date", &self.modified_date)?;
        }
        if !self.notes.is_unset() {
            map.serialize_entry("notes", &self.notes)?;
        }
        if !self.peripheral_name.is_unset() {
            map.serialize_entry("peripheral_name", &self.peripheral_name)?;
        }
        if !self.peripheral_type.is_unset() {
            map.serialize_entry("peripheral_type", &self.peripheral_type)?;
        }
        if !self.policy_type.is_unset() {
            map.serialize_entry("policy_type", &self.policy_type)?;
        }
        if !self.priority.is_unset() {
            map.serialize_entry("priority", &self.priority)?;
        }
        if !self.report_id.is_unset() {
            map.serialize_entry("report_id", &self.report_id)?;
        }
        if !self.resolved_by.is_unset() {
            map.serialize_entry("resolved_by", &self.resolved_by)?;
        }
        if !self.severity.is_unset() {
            map.serialize_entry("severity", &self.severity)?;
        }
        if !self.source.is_unset() {
            map.serialize_entry("source", &self.source)?;
        }
        if !self.source_region.is_unset() {
            map.serialize_entry("source_region", &self.source_region)?;
        }
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        if !self.sub_policy_type.is_unset() {
            map.serialize_entry("sub_policy_type", &self.sub_policy_type)?;
        }
        if !self.tag.is_unset() {
            map.serialize_entry("tag", &self.tag)?;
        }
        if !self.url_domain.is_unset() {
            map.serialize_entry("url_domain", &self.url_domain)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IncidentInventoryEntity {
    pub fn builder() -> IncidentInventoryEntityBuilder {
        IncidentInventoryEntityBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl1_520600aa06d02213b08f9508";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct IncidentInventoryEntityBuilder {
    action: Patch<String>,
    asset_name: Patch<String>,
    assignee_email: Patch<String>,
    assignee_id: Patch<String>,
    assignee_name: Patch<String>,
    control_point: Patch<String>,
    created_date: Patch<FiniteNumber>,
    data_profile_id: Patch<String>,
    destination: Patch<String>,
    incident_id: Patch<String>,
    modified_date: Patch<FiniteNumber>,
    notes: Patch<String>,
    peripheral_name: Patch<String>,
    peripheral_type: Patch<String>,
    policy_type: Patch<String>,
    priority: Patch<FiniteNumber>,
    report_id: Patch<String>,
    resolved_by: Patch<String>,
    severity: Patch<String>,
    source: Patch<String>,
    source_region: Patch<String>,
    status: Patch<String>,
    sub_policy_type: Patch<String>,
    tag: Patch<String>,
    url_domain: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl IncidentInventoryEntityBuilder {
    pub fn action(mut self, value: Patch<String>) -> Self {
        self.action = value;
        self
    }
    pub fn asset_name(mut self, value: Patch<String>) -> Self {
        self.asset_name = value;
        self
    }
    pub fn assignee_email(mut self, value: Patch<String>) -> Self {
        self.assignee_email = value;
        self
    }
    pub fn assignee_id(mut self, value: Patch<String>) -> Self {
        self.assignee_id = value;
        self
    }
    pub fn assignee_name(mut self, value: Patch<String>) -> Self {
        self.assignee_name = value;
        self
    }
    pub fn control_point(mut self, value: Patch<String>) -> Self {
        self.control_point = value;
        self
    }
    pub fn created_date(mut self, value: Patch<FiniteNumber>) -> Self {
        self.created_date = value;
        self
    }
    pub fn data_profile_id(mut self, value: Patch<String>) -> Self {
        self.data_profile_id = value;
        self
    }
    pub fn destination(mut self, value: Patch<String>) -> Self {
        self.destination = value;
        self
    }
    pub fn incident_id(mut self, value: Patch<String>) -> Self {
        self.incident_id = value;
        self
    }
    pub fn modified_date(mut self, value: Patch<FiniteNumber>) -> Self {
        self.modified_date = value;
        self
    }
    pub fn notes(mut self, value: Patch<String>) -> Self {
        self.notes = value;
        self
    }
    pub fn peripheral_name(mut self, value: Patch<String>) -> Self {
        self.peripheral_name = value;
        self
    }
    pub fn peripheral_type(mut self, value: Patch<String>) -> Self {
        self.peripheral_type = value;
        self
    }
    pub fn policy_type(mut self, value: Patch<String>) -> Self {
        self.policy_type = value;
        self
    }
    pub fn priority(mut self, value: Patch<FiniteNumber>) -> Self {
        self.priority = value;
        self
    }
    pub fn report_id(mut self, value: Patch<String>) -> Self {
        self.report_id = value;
        self
    }
    pub fn resolved_by(mut self, value: Patch<String>) -> Self {
        self.resolved_by = value;
        self
    }
    pub fn severity(mut self, value: Patch<String>) -> Self {
        self.severity = value;
        self
    }
    pub fn source(mut self, value: Patch<String>) -> Self {
        self.source = value;
        self
    }
    pub fn source_region(mut self, value: Patch<String>) -> Self {
        self.source_region = value;
        self
    }
    pub fn status(mut self, value: Patch<String>) -> Self {
        self.status = value;
        self
    }
    pub fn sub_policy_type(mut self, value: Patch<String>) -> Self {
        self.sub_policy_type = value;
        self
    }
    pub fn tag(mut self, value: Patch<String>) -> Self {
        self.tag = value;
        self
    }
    pub fn url_domain(mut self, value: Patch<String>) -> Self {
        self.url_domain = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IncidentInventoryEntity> {
        Ok(IncidentInventoryEntity {
            action: self.action,
            asset_name: self.asset_name,
            assignee_email: self.assignee_email,
            assignee_id: self.assignee_id,
            assignee_name: self.assignee_name,
            control_point: self.control_point,
            created_date: self.created_date,
            data_profile_id: self.data_profile_id,
            destination: self.destination,
            incident_id: self.incident_id,
            modified_date: self.modified_date,
            notes: self.notes,
            peripheral_name: self.peripheral_name,
            peripheral_type: self.peripheral_type,
            policy_type: self.policy_type,
            priority: self.priority,
            report_id: self.report_id,
            resolved_by: self.resolved_by,
            severity: self.severity,
            source: self.source,
            source_region: self.source_region,
            status: self.status,
            sub_policy_type: self.sub_policy_type,
            tag: self.tag,
            url_domain: self.url_domain,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<IncidentInventoryEntity> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        IncidentInventoryEntity::parse(value, mode)
    }
}
impl fmt::Debug for IncidentInventoryEntityBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentInventoryEntityBuilder([REDACTED])")
    }
}
impl fmt::Debug for IncidentInventoryEntity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentInventoryEntity([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl1_91489ff958869bf5d921f242`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IncidentInventoryRequest {
    #[serde(rename = "filter", default)]
    pub filter: Patch<String>,
    #[serde(rename = "time_range")]
    pub time_range: IncidentInventoryRequestTimeRange,
    #[serde(rename = "start_time", default)]
    pub start_time: Patch<FiniteNumber>,
    #[serde(rename = "end_time", default)]
    pub end_time: Patch<FiniteNumber>,
    #[serde(rename = "columns", default)]
    pub columns: Patch<Vec<String>>,
    #[serde(rename = "sort_by", default)]
    pub sort_by: Patch<String>,
    #[serde(rename = "sort_order", default)]
    pub sort_order: Patch<String>,
    #[serde(rename = "page_size", default)]
    pub page_size: Patch<FiniteNumber>,
    #[serde(rename = "max_rows", default)]
    pub max_rows: Patch<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IncidentInventoryRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "filter",
            "time_range",
            "start_time",
            "end_time",
            "columns",
            "sort_by",
            "sort_order",
            "page_size",
            "max_rows",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.filter.is_unset() {
            map.serialize_entry("filter", &self.filter)?;
        }
        map.serialize_entry("time_range", &self.time_range)?;
        if !self.start_time.is_unset() {
            map.serialize_entry("start_time", &self.start_time)?;
        }
        if !self.end_time.is_unset() {
            map.serialize_entry("end_time", &self.end_time)?;
        }
        if !self.columns.is_unset() {
            map.serialize_entry("columns", &self.columns)?;
        }
        if !self.sort_by.is_unset() {
            map.serialize_entry("sort_by", &self.sort_by)?;
        }
        if !self.sort_order.is_unset() {
            map.serialize_entry("sort_order", &self.sort_order)?;
        }
        if !self.page_size.is_unset() {
            map.serialize_entry("page_size", &self.page_size)?;
        }
        if !self.max_rows.is_unset() {
            map.serialize_entry("max_rows", &self.max_rows)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IncidentInventoryRequest {
    pub fn builder() -> IncidentInventoryRequestBuilder {
        IncidentInventoryRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl1_91489ff958869bf5d921f242";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct IncidentInventoryRequestBuilder {
    filter: Patch<String>,
    time_range: Option<IncidentInventoryRequestTimeRange>,
    start_time: Patch<FiniteNumber>,
    end_time: Patch<FiniteNumber>,
    columns: Patch<Vec<String>>,
    sort_by: Patch<String>,
    sort_order: Patch<String>,
    page_size: Patch<FiniteNumber>,
    max_rows: Patch<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl IncidentInventoryRequestBuilder {
    pub fn filter(mut self, value: Patch<String>) -> Self {
        self.filter = value;
        self
    }
    pub fn time_range(mut self, value: IncidentInventoryRequestTimeRange) -> Self {
        self.time_range = Some(value);
        self
    }
    pub fn start_time(mut self, value: Patch<FiniteNumber>) -> Self {
        self.start_time = value;
        self
    }
    pub fn end_time(mut self, value: Patch<FiniteNumber>) -> Self {
        self.end_time = value;
        self
    }
    pub fn columns(mut self, value: Patch<Vec<String>>) -> Self {
        self.columns = value;
        self
    }
    pub fn sort_by(mut self, value: Patch<String>) -> Self {
        self.sort_by = value;
        self
    }
    pub fn sort_order(mut self, value: Patch<String>) -> Self {
        self.sort_order = value;
        self
    }
    pub fn page_size(mut self, value: Patch<FiniteNumber>) -> Self {
        self.page_size = value;
        self
    }
    pub fn max_rows(mut self, value: Patch<FiniteNumber>) -> Self {
        self.max_rows = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IncidentInventoryRequest> {
        Ok(IncidentInventoryRequest {
            filter: self.filter,
            time_range: self
                .time_range
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            start_time: self.start_time,
            end_time: self.end_time,
            columns: self.columns,
            sort_by: self.sort_by,
            sort_order: self.sort_order,
            page_size: self.page_size,
            max_rows: self.max_rows,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<IncidentInventoryRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        IncidentInventoryRequest::parse(value, mode)
    }
}
impl fmt::Debug for IncidentInventoryRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentInventoryRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for IncidentInventoryRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentInventoryRequest([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl1_0419910b6e3109c9cdcfb466`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum IncidentInventoryRequestTimeRange {
    HOUR1,
    HOUR3,
    HOUR24,
    DAY7,
    DAY30,
    DAY90,
    CUSTOM,
    Unknown(String),
}
impl IncidentInventoryRequestTimeRange {
    pub fn as_str(&self) -> &str {
        match self {
            Self::HOUR1 => "HOUR_1",
            Self::HOUR3 => "HOUR_3",
            Self::HOUR24 => "HOUR_24",
            Self::DAY7 => "DAY_7",
            Self::DAY30 => "DAY_30",
            Self::DAY90 => "DAY_90",
            Self::CUSTOM => "CUSTOM",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for IncidentInventoryRequestTimeRange {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for IncidentInventoryRequestTimeRange {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "HOUR_1" => Self::HOUR1,
            "HOUR_3" => Self::HOUR3,
            "HOUR_24" => Self::HOUR24,
            "DAY_7" => Self::DAY7,
            "DAY_30" => Self::DAY30,
            "DAY_90" => Self::DAY90,
            "CUSTOM" => Self::CUSTOM,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for IncidentInventoryRequestTimeRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentInventoryRequestTimeRange([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl1_e59d2cf43076d6b9ef3e40f3`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IncidentInventoryResponse {
    #[serde(rename = "rows", default)]
    pub rows: Patch<Vec<IncidentInventoryEntity>>,
    #[serde(rename = "status", default)]
    pub status: Patch<IncidentInventoryResponseStatus>,
    #[serde(rename = "status_description", default)]
    pub status_description: Patch<String>,
    #[serde(rename = "query_token", default)]
    pub query_token: Patch<String>,
    #[serde(rename = "total_rows", default)]
    pub total_rows: Patch<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IncidentInventoryResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "rows",
            "status",
            "status_description",
            "query_token",
            "total_rows",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.rows.is_unset() {
            map.serialize_entry("rows", &self.rows)?;
        }
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        if !self.status_description.is_unset() {
            map.serialize_entry("status_description", &self.status_description)?;
        }
        if !self.query_token.is_unset() {
            map.serialize_entry("query_token", &self.query_token)?;
        }
        if !self.total_rows.is_unset() {
            map.serialize_entry("total_rows", &self.total_rows)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IncidentInventoryResponse {
    pub fn builder() -> IncidentInventoryResponseBuilder {
        IncidentInventoryResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl1_e59d2cf43076d6b9ef3e40f3";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct IncidentInventoryResponseBuilder {
    rows: Patch<Vec<IncidentInventoryEntity>>,
    status: Patch<IncidentInventoryResponseStatus>,
    status_description: Patch<String>,
    query_token: Patch<String>,
    total_rows: Patch<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl IncidentInventoryResponseBuilder {
    pub fn rows(mut self, value: Patch<Vec<IncidentInventoryEntity>>) -> Self {
        self.rows = value;
        self
    }
    pub fn status(mut self, value: Patch<IncidentInventoryResponseStatus>) -> Self {
        self.status = value;
        self
    }
    pub fn status_description(mut self, value: Patch<String>) -> Self {
        self.status_description = value;
        self
    }
    pub fn query_token(mut self, value: Patch<String>) -> Self {
        self.query_token = value;
        self
    }
    pub fn total_rows(mut self, value: Patch<FiniteNumber>) -> Self {
        self.total_rows = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IncidentInventoryResponse> {
        Ok(IncidentInventoryResponse {
            rows: self.rows,
            status: self.status,
            status_description: self.status_description,
            query_token: self.query_token,
            total_rows: self.total_rows,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<IncidentInventoryResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        IncidentInventoryResponse::parse(value, mode)
    }
}
impl fmt::Debug for IncidentInventoryResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentInventoryResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for IncidentInventoryResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentInventoryResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl1_3562977698ba7b157d3b9711`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum IncidentInventoryResponseStatus {
    READY,
    PENDING,
    Unknown(String),
}
impl IncidentInventoryResponseStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::READY => "READY",
            Self::PENDING => "PENDING",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for IncidentInventoryResponseStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for IncidentInventoryResponseStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "READY" => Self::READY,
            "PENDING" => Self::PENDING,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for IncidentInventoryResponseStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentInventoryResponseStatus([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl1_0e8964d23f5adadb01bef9c7`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IncidentUpdateDetails {
    #[serde(rename = "notes", default)]
    pub notes: Patch<String>,
    #[serde(rename = "assignee_id", default)]
    pub assignee_id: Patch<String>,
    #[serde(rename = "assignee_email", default)]
    pub assignee_email: Patch<String>,
    #[serde(rename = "assignee_display_name", default)]
    pub assignee_display_name: Patch<String>,
    #[serde(rename = "resolved_by", default)]
    pub resolved_by: Patch<String>,
    #[serde(rename = "resolution_status", default)]
    pub resolution_status: Patch<String>,
    #[serde(rename = "priority", default)]
    pub priority: Patch<FiniteNumber>,
    #[serde(rename = "tag", default)]
    pub tag: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IncidentUpdateDetails {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "notes",
            "assignee_id",
            "assignee_email",
            "assignee_display_name",
            "resolved_by",
            "resolution_status",
            "priority",
            "tag",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.notes.is_unset() {
            map.serialize_entry("notes", &self.notes)?;
        }
        if !self.assignee_id.is_unset() {
            map.serialize_entry("assignee_id", &self.assignee_id)?;
        }
        if !self.assignee_email.is_unset() {
            map.serialize_entry("assignee_email", &self.assignee_email)?;
        }
        if !self.assignee_display_name.is_unset() {
            map.serialize_entry("assignee_display_name", &self.assignee_display_name)?;
        }
        if !self.resolved_by.is_unset() {
            map.serialize_entry("resolved_by", &self.resolved_by)?;
        }
        if !self.resolution_status.is_unset() {
            map.serialize_entry("resolution_status", &self.resolution_status)?;
        }
        if !self.priority.is_unset() {
            map.serialize_entry("priority", &self.priority)?;
        }
        if !self.tag.is_unset() {
            map.serialize_entry("tag", &self.tag)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IncidentUpdateDetails {
    pub fn builder() -> IncidentUpdateDetailsBuilder {
        IncidentUpdateDetailsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl1_0e8964d23f5adadb01bef9c7";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct IncidentUpdateDetailsBuilder {
    notes: Patch<String>,
    assignee_id: Patch<String>,
    assignee_email: Patch<String>,
    assignee_display_name: Patch<String>,
    resolved_by: Patch<String>,
    resolution_status: Patch<String>,
    priority: Patch<FiniteNumber>,
    tag: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl IncidentUpdateDetailsBuilder {
    pub fn notes(mut self, value: Patch<String>) -> Self {
        self.notes = value;
        self
    }
    pub fn assignee_id(mut self, value: Patch<String>) -> Self {
        self.assignee_id = value;
        self
    }
    pub fn assignee_email(mut self, value: Patch<String>) -> Self {
        self.assignee_email = value;
        self
    }
    pub fn assignee_display_name(mut self, value: Patch<String>) -> Self {
        self.assignee_display_name = value;
        self
    }
    pub fn resolved_by(mut self, value: Patch<String>) -> Self {
        self.resolved_by = value;
        self
    }
    pub fn resolution_status(mut self, value: Patch<String>) -> Self {
        self.resolution_status = value;
        self
    }
    pub fn priority(mut self, value: Patch<FiniteNumber>) -> Self {
        self.priority = value;
        self
    }
    pub fn tag(mut self, value: Patch<String>) -> Self {
        self.tag = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IncidentUpdateDetails> {
        Ok(IncidentUpdateDetails {
            notes: self.notes,
            assignee_id: self.assignee_id,
            assignee_email: self.assignee_email,
            assignee_display_name: self.assignee_display_name,
            resolved_by: self.resolved_by,
            resolution_status: self.resolution_status,
            priority: self.priority,
            tag: self.tag,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<IncidentUpdateDetails> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        IncidentUpdateDetails::parse(value, mode)
    }
}
impl fmt::Debug for IncidentUpdateDetailsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentUpdateDetailsBuilder([REDACTED])")
    }
}
impl fmt::Debug for IncidentUpdateDetails {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentUpdateDetails([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl1_1dc498fbb38bd9449b9e439d`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IncidentUpdateRequest {
    #[serde(rename = "incident_ids")]
    pub incident_ids: Vec<String>,
    #[serde(rename = "update_details")]
    pub update_details: IncidentUpdateDetails,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IncidentUpdateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["incident_ids", "update_details"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("incident_ids", &self.incident_ids)?;
        map.serialize_entry("update_details", &self.update_details)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IncidentUpdateRequest {
    pub fn builder() -> IncidentUpdateRequestBuilder {
        IncidentUpdateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl1_1dc498fbb38bd9449b9e439d";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct IncidentUpdateRequestBuilder {
    incident_ids: Option<Vec<String>>,
    update_details: Option<IncidentUpdateDetails>,
    extensions: Extensions<JsonValue>,
}
impl IncidentUpdateRequestBuilder {
    pub fn incident_ids(mut self, value: Vec<String>) -> Self {
        self.incident_ids = Some(value);
        self
    }
    pub fn update_details(mut self, value: IncidentUpdateDetails) -> Self {
        self.update_details = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IncidentUpdateRequest> {
        Ok(IncidentUpdateRequest {
            incident_ids: self
                .incident_ids
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            update_details: self
                .update_details
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<IncidentUpdateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        IncidentUpdateRequest::parse(value, mode)
    }
}
impl fmt::Debug for IncidentUpdateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentUpdateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for IncidentUpdateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentUpdateRequest([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl1_fbc4b99f56b23c4635be49ee`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IncidentUpdateResults {
    #[serde(rename = "success", default)]
    pub success: Patch<FiniteNumber>,
    #[serde(rename = "error", default)]
    pub error: Patch<ErrorInfo>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IncidentUpdateResults {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["success", "error"];
        if self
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
        if !self.error.is_unset() {
            map.serialize_entry("error", &self.error)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IncidentUpdateResults {
    pub fn builder() -> IncidentUpdateResultsBuilder {
        IncidentUpdateResultsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl1_fbc4b99f56b23c4635be49ee";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct IncidentUpdateResultsBuilder {
    success: Patch<FiniteNumber>,
    error: Patch<ErrorInfo>,
    extensions: Extensions<JsonValue>,
}
impl IncidentUpdateResultsBuilder {
    pub fn success(mut self, value: Patch<FiniteNumber>) -> Self {
        self.success = value;
        self
    }
    pub fn error(mut self, value: Patch<ErrorInfo>) -> Self {
        self.error = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IncidentUpdateResults> {
        Ok(IncidentUpdateResults {
            success: self.success,
            error: self.error,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<IncidentUpdateResults> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        IncidentUpdateResults::parse(value, mode)
    }
}
impl fmt::Debug for IncidentUpdateResultsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentUpdateResultsBuilder([REDACTED])")
    }
}
impl fmt::Debug for IncidentUpdateResults {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentUpdateResults([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl1_e0bbc7f1e6cf2749b1634ed8`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PeripheralInfo {
    #[serde(rename = "group_id", default)]
    pub group_id: Patch<String>,
    #[serde(rename = "group_name", default)]
    pub group_name: Patch<String>,
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "is_known", default)]
    pub is_known: Patch<bool>,
    #[serde(rename = "manufacturer_name", default)]
    pub manufacturer_name: Patch<String>,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "product_id", default)]
    pub product_id: Patch<String>,
    #[serde(rename = "product_name", default)]
    pub product_name: Patch<String>,
    #[serde(rename = "serial_number", default)]
    pub serial_number: Patch<String>,
    #[serde(rename = "type", default)]
    pub r#type: Patch<String>,
    #[serde(rename = "vendor_id", default)]
    pub vendor_id: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PeripheralInfo {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "group_id",
            "group_name",
            "id",
            "is_known",
            "manufacturer_name",
            "name",
            "product_id",
            "product_name",
            "serial_number",
            "type",
            "vendor_id",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.group_id.is_unset() {
            map.serialize_entry("group_id", &self.group_id)?;
        }
        if !self.group_name.is_unset() {
            map.serialize_entry("group_name", &self.group_name)?;
        }
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        if !self.is_known.is_unset() {
            map.serialize_entry("is_known", &self.is_known)?;
        }
        if !self.manufacturer_name.is_unset() {
            map.serialize_entry("manufacturer_name", &self.manufacturer_name)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.product_id.is_unset() {
            map.serialize_entry("product_id", &self.product_id)?;
        }
        if !self.product_name.is_unset() {
            map.serialize_entry("product_name", &self.product_name)?;
        }
        if !self.serial_number.is_unset() {
            map.serialize_entry("serial_number", &self.serial_number)?;
        }
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        if !self.vendor_id.is_unset() {
            map.serialize_entry("vendor_id", &self.vendor_id)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PeripheralInfo {
    pub fn builder() -> PeripheralInfoBuilder {
        PeripheralInfoBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl1_e0bbc7f1e6cf2749b1634ed8";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PeripheralInfoBuilder {
    group_id: Patch<String>,
    group_name: Patch<String>,
    id: Patch<String>,
    is_known: Patch<bool>,
    manufacturer_name: Patch<String>,
    name: Patch<String>,
    product_id: Patch<String>,
    product_name: Patch<String>,
    serial_number: Patch<String>,
    r#type: Patch<String>,
    vendor_id: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl PeripheralInfoBuilder {
    pub fn group_id(mut self, value: Patch<String>) -> Self {
        self.group_id = value;
        self
    }
    pub fn group_name(mut self, value: Patch<String>) -> Self {
        self.group_name = value;
        self
    }
    pub fn id(mut self, value: Patch<String>) -> Self {
        self.id = value;
        self
    }
    pub fn is_known(mut self, value: Patch<bool>) -> Self {
        self.is_known = value;
        self
    }
    pub fn manufacturer_name(mut self, value: Patch<String>) -> Self {
        self.manufacturer_name = value;
        self
    }
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn product_id(mut self, value: Patch<String>) -> Self {
        self.product_id = value;
        self
    }
    pub fn product_name(mut self, value: Patch<String>) -> Self {
        self.product_name = value;
        self
    }
    pub fn serial_number(mut self, value: Patch<String>) -> Self {
        self.serial_number = value;
        self
    }
    pub fn r#type(mut self, value: Patch<String>) -> Self {
        self.r#type = value;
        self
    }
    pub fn vendor_id(mut self, value: Patch<String>) -> Self {
        self.vendor_id = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PeripheralInfo> {
        Ok(PeripheralInfo {
            group_id: self.group_id,
            group_name: self.group_name,
            id: self.id,
            is_known: self.is_known,
            manufacturer_name: self.manufacturer_name,
            name: self.name,
            product_id: self.product_id,
            product_name: self.product_name,
            serial_number: self.serial_number,
            r#type: self.r#type,
            vendor_id: self.vendor_id,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<PeripheralInfo> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        PeripheralInfo::parse(value, mode)
    }
}
impl fmt::Debug for PeripheralInfoBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PeripheralInfoBuilder([REDACTED])")
    }
}
impl fmt::Debug for PeripheralInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PeripheralInfo([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl1_ba923d91753145bd11492206`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct Policy {
    #[serde(rename = "policy_id", default)]
    pub policy_id: Patch<String>,
    #[serde(rename = "policy_type", default)]
    pub policy_type: Patch<String>,
    #[serde(rename = "policy_version", default)]
    pub policy_version: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for Policy {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["policy_id", "policy_type", "policy_version"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.policy_id.is_unset() {
            map.serialize_entry("policy_id", &self.policy_id)?;
        }
        if !self.policy_type.is_unset() {
            map.serialize_entry("policy_type", &self.policy_type)?;
        }
        if !self.policy_version.is_unset() {
            map.serialize_entry("policy_version", &self.policy_version)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl Policy {
    pub fn builder() -> PolicyBuilder {
        PolicyBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl1_ba923d91753145bd11492206";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PolicyBuilder {
    policy_id: Patch<String>,
    policy_type: Patch<String>,
    policy_version: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl PolicyBuilder {
    pub fn policy_id(mut self, value: Patch<String>) -> Self {
        self.policy_id = value;
        self
    }
    pub fn policy_type(mut self, value: Patch<String>) -> Self {
        self.policy_type = value;
        self
    }
    pub fn policy_version(mut self, value: Patch<String>) -> Self {
        self.policy_version = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<Policy> {
        Ok(Policy {
            policy_id: self.policy_id,
            policy_type: self.policy_type,
            policy_version: self.policy_version,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<Policy> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        Policy::parse(value, mode)
    }
}
impl fmt::Debug for PolicyBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PolicyBuilder([REDACTED])")
    }
}
impl fmt::Debug for Policy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Policy([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl1_4bdd34bcb0e7562f207431f1`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ResultsDownloadRequest {
    #[serde(rename = "filter", default)]
    pub filter: Patch<String>,
    #[serde(rename = "time_range")]
    pub time_range: ResultsDownloadRequestTimeRange,
    #[serde(rename = "start_time", default)]
    pub start_time: Patch<FiniteNumber>,
    #[serde(rename = "end_time", default)]
    pub end_time: Patch<FiniteNumber>,
    #[serde(rename = "columns", default)]
    pub columns: Patch<Vec<String>>,
    #[serde(rename = "sort_by", default)]
    pub sort_by: Patch<String>,
    #[serde(rename = "sort_order", default)]
    pub sort_order: Patch<String>,
    #[serde(rename = "max_rows", default)]
    pub max_rows: Patch<FiniteNumber>,
    #[serde(rename = "token", default)]
    pub token: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ResultsDownloadRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "filter",
            "time_range",
            "start_time",
            "end_time",
            "columns",
            "sort_by",
            "sort_order",
            "max_rows",
            "token",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.filter.is_unset() {
            map.serialize_entry("filter", &self.filter)?;
        }
        map.serialize_entry("time_range", &self.time_range)?;
        if !self.start_time.is_unset() {
            map.serialize_entry("start_time", &self.start_time)?;
        }
        if !self.end_time.is_unset() {
            map.serialize_entry("end_time", &self.end_time)?;
        }
        if !self.columns.is_unset() {
            map.serialize_entry("columns", &self.columns)?;
        }
        if !self.sort_by.is_unset() {
            map.serialize_entry("sort_by", &self.sort_by)?;
        }
        if !self.sort_order.is_unset() {
            map.serialize_entry("sort_order", &self.sort_order)?;
        }
        if !self.max_rows.is_unset() {
            map.serialize_entry("max_rows", &self.max_rows)?;
        }
        if !self.token.is_unset() {
            map.serialize_entry("token", &self.token)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ResultsDownloadRequest {
    pub fn builder() -> ResultsDownloadRequestBuilder {
        ResultsDownloadRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl1_4bdd34bcb0e7562f207431f1";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ResultsDownloadRequestBuilder {
    filter: Patch<String>,
    time_range: Option<ResultsDownloadRequestTimeRange>,
    start_time: Patch<FiniteNumber>,
    end_time: Patch<FiniteNumber>,
    columns: Patch<Vec<String>>,
    sort_by: Patch<String>,
    sort_order: Patch<String>,
    max_rows: Patch<FiniteNumber>,
    token: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl ResultsDownloadRequestBuilder {
    pub fn filter(mut self, value: Patch<String>) -> Self {
        self.filter = value;
        self
    }
    pub fn time_range(mut self, value: ResultsDownloadRequestTimeRange) -> Self {
        self.time_range = Some(value);
        self
    }
    pub fn start_time(mut self, value: Patch<FiniteNumber>) -> Self {
        self.start_time = value;
        self
    }
    pub fn end_time(mut self, value: Patch<FiniteNumber>) -> Self {
        self.end_time = value;
        self
    }
    pub fn columns(mut self, value: Patch<Vec<String>>) -> Self {
        self.columns = value;
        self
    }
    pub fn sort_by(mut self, value: Patch<String>) -> Self {
        self.sort_by = value;
        self
    }
    pub fn sort_order(mut self, value: Patch<String>) -> Self {
        self.sort_order = value;
        self
    }
    pub fn max_rows(mut self, value: Patch<FiniteNumber>) -> Self {
        self.max_rows = value;
        self
    }
    pub fn token(mut self, value: Patch<String>) -> Self {
        self.token = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ResultsDownloadRequest> {
        Ok(ResultsDownloadRequest {
            filter: self.filter,
            time_range: self
                .time_range
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            start_time: self.start_time,
            end_time: self.end_time,
            columns: self.columns,
            sort_by: self.sort_by,
            sort_order: self.sort_order,
            max_rows: self.max_rows,
            token: self.token,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ResultsDownloadRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ResultsDownloadRequest::parse(value, mode)
    }
}
impl fmt::Debug for ResultsDownloadRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ResultsDownloadRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for ResultsDownloadRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ResultsDownloadRequest([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl1_8488a6e9505d1bdbfa3267d2`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ResultsDownloadRequestTimeRange {
    HOUR1,
    HOUR3,
    HOUR24,
    DAY7,
    DAY30,
    DAY90,
    CUSTOM,
    Unknown(String),
}
impl ResultsDownloadRequestTimeRange {
    pub fn as_str(&self) -> &str {
        match self {
            Self::HOUR1 => "HOUR_1",
            Self::HOUR3 => "HOUR_3",
            Self::HOUR24 => "HOUR_24",
            Self::DAY7 => "DAY_7",
            Self::DAY30 => "DAY_30",
            Self::DAY90 => "DAY_90",
            Self::CUSTOM => "CUSTOM",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for ResultsDownloadRequestTimeRange {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ResultsDownloadRequestTimeRange {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "HOUR_1" => Self::HOUR1,
            "HOUR_3" => Self::HOUR3,
            "HOUR_24" => Self::HOUR24,
            "DAY_7" => Self::DAY7,
            "DAY_30" => Self::DAY30,
            "DAY_90" => Self::DAY90,
            "CUSTOM" => Self::CUSTOM,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ResultsDownloadRequestTimeRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ResultsDownloadRequestTimeRange([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl1_51602a0d8c36f5bd715c39dc`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ResultsDownloadResponse {
    #[serde(rename = "download_url", default)]
    pub download_url: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ResultsDownloadResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["download_url"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.download_url.is_unset() {
            map.serialize_entry("download_url", &self.download_url)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ResultsDownloadResponse {
    pub fn builder() -> ResultsDownloadResponseBuilder {
        ResultsDownloadResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl1_51602a0d8c36f5bd715c39dc";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ResultsDownloadResponseBuilder {
    download_url: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl ResultsDownloadResponseBuilder {
    pub fn download_url(mut self, value: Patch<String>) -> Self {
        self.download_url = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ResultsDownloadResponse> {
        Ok(ResultsDownloadResponse {
            download_url: self.download_url,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ResultsDownloadResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ResultsDownloadResponse::parse(value, mode)
    }
}
impl fmt::Debug for ResultsDownloadResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ResultsDownloadResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ResultsDownloadResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ResultsDownloadResponse([REDACTED])")
    }
}
