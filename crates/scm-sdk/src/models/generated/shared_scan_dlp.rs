//! Generated native models. Regenerate with tools/generate_models.py.
#![allow(clippy::large_enum_variant)]
#![allow(unused_imports)]
use super::support::*;
use super::*;
use crate::data::{FiniteNumber, JsonObject, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract for frozen schema `s007894`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DlpPatternDetection {
    #[serde(rename = "data_pattern_id", default)]
    pub data_pattern_id: Optional<String>,
    #[serde(rename = "version", default)]
    pub version: Optional<FiniteNumber>,
    #[serde(rename = "name", default)]
    pub name: Optional<String>,
    #[serde(rename = "high_confidence_detections", default)]
    pub high_confidence_detections: Optional<Offset>,
    #[serde(rename = "medium_confidence_detections", default)]
    pub medium_confidence_detections: Optional<Offset>,
    #[serde(rename = "low_confidence_detections", default)]
    pub low_confidence_detections: Optional<Offset>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DlpPatternDetection {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "data_pattern_id",
            "version",
            "name",
            "high_confidence_detections",
            "medium_confidence_detections",
            "low_confidence_detections",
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
        if !self.data_pattern_id.is_unset() {
            map.serialize_entry("data_pattern_id", &self.data_pattern_id)?;
        }
        if !self.version.is_unset() {
            map.serialize_entry("version", &self.version)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.high_confidence_detections.is_unset() {
            map.serialize_entry(
                "high_confidence_detections",
                &self.high_confidence_detections,
            )?;
        }
        if !self.medium_confidence_detections.is_unset() {
            map.serialize_entry(
                "medium_confidence_detections",
                &self.medium_confidence_detections,
            )?;
        }
        if !self.low_confidence_detections.is_unset() {
            map.serialize_entry("low_confidence_detections", &self.low_confidence_detections)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DlpPatternDetection {
    pub fn builder() -> DlpPatternDetectionBuilder {
        DlpPatternDetectionBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007894";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DlpPatternDetectionBuilder {
    data_pattern_id: Optional<String>,
    version: Optional<FiniteNumber>,
    name: Optional<String>,
    high_confidence_detections: Optional<Offset>,
    medium_confidence_detections: Optional<Offset>,
    low_confidence_detections: Optional<Offset>,
    extensions: Extensions<JsonValue>,
}
impl DlpPatternDetectionBuilder {
    pub fn data_pattern_id(mut self, value: Optional<String>) -> Self {
        self.data_pattern_id = value;
        self
    }
    pub fn version(mut self, value: Optional<FiniteNumber>) -> Self {
        self.version = value;
        self
    }
    pub fn name(mut self, value: Optional<String>) -> Self {
        self.name = value;
        self
    }
    pub fn high_confidence_detections(mut self, value: Optional<Offset>) -> Self {
        self.high_confidence_detections = value;
        self
    }
    pub fn medium_confidence_detections(mut self, value: Optional<Offset>) -> Self {
        self.medium_confidence_detections = value;
        self
    }
    pub fn low_confidence_detections(mut self, value: Optional<Offset>) -> Self {
        self.low_confidence_detections = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DlpPatternDetection> {
        Ok(DlpPatternDetection {
            data_pattern_id: self.data_pattern_id,
            version: self.version,
            name: self.name,
            high_confidence_detections: self.high_confidence_detections,
            medium_confidence_detections: self.medium_confidence_detections,
            low_confidence_detections: self.low_confidence_detections,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DlpPatternDetection> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DlpPatternDetection::parse(value, mode)
    }
}
impl fmt::Debug for DlpPatternDetectionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DlpPatternDetectionBuilder([REDACTED])")
    }
}
impl fmt::Debug for DlpPatternDetection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DlpPatternDetection([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007965`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DlpReport {
    #[serde(rename = "dlp_report_id", default)]
    pub dlp_report_id: Patch<String>,
    #[serde(rename = "dlp_profile_name", default)]
    pub dlp_profile_name: Patch<String>,
    #[serde(rename = "dlp_profile_id", default)]
    pub dlp_profile_id: Patch<String>,
    #[serde(rename = "dlp_profile_version", default)]
    pub dlp_profile_version: Patch<FiniteNumber>,
    #[serde(rename = "data_pattern_rule1_verdict", default)]
    pub data_pattern_rule1_verdict: Patch<String>,
    #[serde(rename = "data_pattern_rule2_verdict", default)]
    pub data_pattern_rule2_verdict: Patch<String>,
    #[serde(rename = "data_pattern_detection_offsets", default)]
    pub data_pattern_detection_offsets: Patch<Vec<DlpPatternDetection>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DlpReport {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "dlp_report_id",
            "dlp_profile_name",
            "dlp_profile_id",
            "dlp_profile_version",
            "data_pattern_rule1_verdict",
            "data_pattern_rule2_verdict",
            "data_pattern_detection_offsets",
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
        if !self.dlp_report_id.is_unset() {
            map.serialize_entry("dlp_report_id", &self.dlp_report_id)?;
        }
        if !self.dlp_profile_name.is_unset() {
            map.serialize_entry("dlp_profile_name", &self.dlp_profile_name)?;
        }
        if !self.dlp_profile_id.is_unset() {
            map.serialize_entry("dlp_profile_id", &self.dlp_profile_id)?;
        }
        if !self.dlp_profile_version.is_unset() {
            map.serialize_entry("dlp_profile_version", &self.dlp_profile_version)?;
        }
        if !self.data_pattern_rule1_verdict.is_unset() {
            map.serialize_entry(
                "data_pattern_rule1_verdict",
                &self.data_pattern_rule1_verdict,
            )?;
        }
        if !self.data_pattern_rule2_verdict.is_unset() {
            map.serialize_entry(
                "data_pattern_rule2_verdict",
                &self.data_pattern_rule2_verdict,
            )?;
        }
        if !self.data_pattern_detection_offsets.is_unset() {
            map.serialize_entry(
                "data_pattern_detection_offsets",
                &self.data_pattern_detection_offsets,
            )?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DlpReport {
    pub fn builder() -> DlpReportBuilder {
        DlpReportBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007965";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DlpReportBuilder {
    dlp_report_id: Patch<String>,
    dlp_profile_name: Patch<String>,
    dlp_profile_id: Patch<String>,
    dlp_profile_version: Patch<FiniteNumber>,
    data_pattern_rule1_verdict: Patch<String>,
    data_pattern_rule2_verdict: Patch<String>,
    data_pattern_detection_offsets: Patch<Vec<DlpPatternDetection>>,
    extensions: Extensions<JsonValue>,
}
impl DlpReportBuilder {
    pub fn dlp_report_id(mut self, value: Patch<String>) -> Self {
        self.dlp_report_id = value;
        self
    }
    pub fn dlp_profile_name(mut self, value: Patch<String>) -> Self {
        self.dlp_profile_name = value;
        self
    }
    pub fn dlp_profile_id(mut self, value: Patch<String>) -> Self {
        self.dlp_profile_id = value;
        self
    }
    pub fn dlp_profile_version(mut self, value: Patch<FiniteNumber>) -> Self {
        self.dlp_profile_version = value;
        self
    }
    pub fn data_pattern_rule1_verdict(mut self, value: Patch<String>) -> Self {
        self.data_pattern_rule1_verdict = value;
        self
    }
    pub fn data_pattern_rule2_verdict(mut self, value: Patch<String>) -> Self {
        self.data_pattern_rule2_verdict = value;
        self
    }
    pub fn data_pattern_detection_offsets(
        mut self,
        value: Patch<Vec<DlpPatternDetection>>,
    ) -> Self {
        self.data_pattern_detection_offsets = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DlpReport> {
        Ok(DlpReport {
            dlp_report_id: self.dlp_report_id,
            dlp_profile_name: self.dlp_profile_name,
            dlp_profile_id: self.dlp_profile_id,
            dlp_profile_version: self.dlp_profile_version,
            data_pattern_rule1_verdict: self.data_pattern_rule1_verdict,
            data_pattern_rule2_verdict: self.data_pattern_rule2_verdict,
            data_pattern_detection_offsets: self.data_pattern_detection_offsets,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<DlpReport> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DlpReport::parse(value, mode)
    }
}
impl fmt::Debug for DlpReportBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DlpReportBuilder([REDACTED])")
    }
}
impl fmt::Debug for DlpReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DlpReport([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007891`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Offset(Sequence<Vec<FiniteNumber>>);
impl Offset {
    pub fn new(value: Sequence<Vec<FiniteNumber>>) -> Self {
        Self(value)
    }
    pub fn as_inner(&self) -> &Sequence<Vec<FiniteNumber>> {
        &self.0
    }
    pub fn into_inner(self) -> Sequence<Vec<FiniteNumber>> {
        self.0
    }
}
impl fmt::Debug for Offset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Offset([REDACTED])")
    }
}
