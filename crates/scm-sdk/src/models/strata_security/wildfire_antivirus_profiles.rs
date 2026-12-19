//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.security.wildfire_antivirus_profiles`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.security.wildfire_antivirus_profiles.WildfireAvAnalysis`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum WildfireAvAnalysis {
    PublicCloud,
    PrivateCloud,
    Unknown(String),
}
impl WildfireAvAnalysis {
    pub fn as_str(&self) -> &str {
        match self {
            Self::PublicCloud => "public-cloud",
            Self::PrivateCloud => "private-cloud",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for WildfireAvAnalysis {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for WildfireAvAnalysis {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "public-cloud" => Self::PublicCloud,
            "private-cloud" => Self::PrivateCloud,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for WildfireAvAnalysis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WildfireAvAnalysis([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.security.wildfire_antivirus_profiles.WildfireAvDirection`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum WildfireAvDirection {
    Download,
    Upload,
    Both,
    Unknown(String),
}
impl WildfireAvDirection {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Download => "download",
            Self::Upload => "upload",
            Self::Both => "both",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for WildfireAvDirection {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for WildfireAvDirection {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "download" => Self::Download,
            "upload" => Self::Upload,
            "both" => Self::Both,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for WildfireAvDirection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WildfireAvDirection([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.wildfire_antivirus_profiles.WildfireAvMlavExceptionEntry`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct WildfireAvMlavExceptionEntry {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "filename")]
    pub filename: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for WildfireAvMlavExceptionEntry {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["description", "filename", "name"];
        if self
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
        map.serialize_entry("filename", &self.filename)?;
        map.serialize_entry("name", &self.name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl WildfireAvMlavExceptionEntry {
    pub fn builder() -> WildfireAvMlavExceptionEntryBuilder {
        <WildfireAvMlavExceptionEntryBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct WildfireAvMlavExceptionEntryBuilder {
    description: Patch<String>,
    filename: Option<String>,
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl WildfireAvMlavExceptionEntryBuilder {
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn filename(mut self, value: String) -> Self {
        self.filename = Some(value);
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
    pub fn build(self) -> crate::Result<WildfireAvMlavExceptionEntry> {
        Ok(WildfireAvMlavExceptionEntry {
            description: self.description,
            filename: self
                .filename
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for WildfireAvMlavExceptionEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WildfireAvMlavExceptionEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for WildfireAvMlavExceptionEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WildfireAvMlavExceptionEntry([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.wildfire_antivirus_profiles.WildfireAvProfileBase`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct WildfireAvProfileBase {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "mlav_exception", default)]
    pub mlav_exception: Patch<Vec<WildfireAvMlavExceptionEntry>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "packet_capture", default)]
    pub packet_capture: Patch<bool>,
    #[serde(rename = "rules")]
    pub rules: Vec<WildfireAvRuleBase>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "threat_exception", default)]
    pub threat_exception: Patch<Vec<WildfireAvThreatExceptionEntry>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for WildfireAvProfileBase {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device",
            "folder",
            "mlav_exception",
            "name",
            "packet_capture",
            "rules",
            "snippet",
            "threat_exception",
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
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.mlav_exception.is_unset() {
            map.serialize_entry("mlav_exception", &self.mlav_exception)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.packet_capture.is_unset() {
            map.serialize_entry("packet_capture", &self.packet_capture)?;
        }
        map.serialize_entry("rules", &self.rules)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.threat_exception.is_unset() {
            map.serialize_entry("threat_exception", &self.threat_exception)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl WildfireAvProfileBase {
    pub fn builder() -> WildfireAvProfileBaseBuilder {
        <WildfireAvProfileBaseBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct WildfireAvProfileBaseBuilder {
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    mlav_exception: Patch<Vec<WildfireAvMlavExceptionEntry>>,
    name: Option<String>,
    packet_capture: Patch<bool>,
    rules: Option<Vec<WildfireAvRuleBase>>,
    snippet: Patch<String>,
    threat_exception: Patch<Vec<WildfireAvThreatExceptionEntry>>,
    extensions: Extensions<JsonValue>,
}
impl WildfireAvProfileBaseBuilder {
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn mlav_exception(mut self, value: Patch<Vec<WildfireAvMlavExceptionEntry>>) -> Self {
        self.mlav_exception = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn packet_capture(mut self, value: Patch<bool>) -> Self {
        self.packet_capture = value;
        self
    }
    pub fn rules(mut self, value: Vec<WildfireAvRuleBase>) -> Self {
        self.rules = Some(value);
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn threat_exception(mut self, value: Patch<Vec<WildfireAvThreatExceptionEntry>>) -> Self {
        self.threat_exception = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<WildfireAvProfileBase> {
        Ok(WildfireAvProfileBase {
            description: self.description,
            device: self.device,
            folder: self.folder,
            mlav_exception: self.mlav_exception,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            packet_capture: self.packet_capture,
            rules: self
                .rules
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            threat_exception: self.threat_exception,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for WildfireAvProfileBaseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WildfireAvProfileBaseBuilder([REDACTED])")
    }
}
impl fmt::Debug for WildfireAvProfileBase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WildfireAvProfileBase([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.wildfire_antivirus_profiles.WildfireAvProfileCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct WildfireAvProfileCreateModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "mlav_exception", default)]
    pub mlav_exception: Patch<Vec<WildfireAvMlavExceptionEntry>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "packet_capture", default)]
    pub packet_capture: Patch<bool>,
    #[serde(rename = "rules")]
    pub rules: Vec<WildfireAvRuleBase>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "threat_exception", default)]
    pub threat_exception: Patch<Vec<WildfireAvThreatExceptionEntry>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for WildfireAvProfileCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device",
            "folder",
            "mlav_exception",
            "name",
            "packet_capture",
            "rules",
            "snippet",
            "threat_exception",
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
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.mlav_exception.is_unset() {
            map.serialize_entry("mlav_exception", &self.mlav_exception)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.packet_capture.is_unset() {
            map.serialize_entry("packet_capture", &self.packet_capture)?;
        }
        map.serialize_entry("rules", &self.rules)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.threat_exception.is_unset() {
            map.serialize_entry("threat_exception", &self.threat_exception)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl WildfireAvProfileCreateModel {
    pub fn builder() -> WildfireAvProfileCreateModelBuilder {
        <WildfireAvProfileCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct WildfireAvProfileCreateModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    mlav_exception: Patch<Vec<WildfireAvMlavExceptionEntry>>,
    name: Option<String>,
    packet_capture: Patch<bool>,
    rules: Option<Vec<WildfireAvRuleBase>>,
    snippet: Patch<String>,
    threat_exception: Patch<Vec<WildfireAvThreatExceptionEntry>>,
    extensions: Extensions<JsonValue>,
}
impl WildfireAvProfileCreateModelBuilder {
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn mlav_exception(mut self, value: Patch<Vec<WildfireAvMlavExceptionEntry>>) -> Self {
        self.mlav_exception = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn packet_capture(mut self, value: Patch<bool>) -> Self {
        self.packet_capture = value;
        self
    }
    pub fn rules(mut self, value: Vec<WildfireAvRuleBase>) -> Self {
        self.rules = Some(value);
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn threat_exception(mut self, value: Patch<Vec<WildfireAvThreatExceptionEntry>>) -> Self {
        self.threat_exception = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<WildfireAvProfileCreateModel> {
        Ok(WildfireAvProfileCreateModel {
            description: self.description,
            device: self.device,
            folder: self.folder,
            mlav_exception: self.mlav_exception,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            packet_capture: self.packet_capture,
            rules: self
                .rules
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            threat_exception: self.threat_exception,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for WildfireAvProfileCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WildfireAvProfileCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for WildfireAvProfileCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WildfireAvProfileCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.wildfire_antivirus_profiles.WildfireAvProfileResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct WildfireAvProfileResponseModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "mlav_exception", default)]
    pub mlav_exception: Patch<Vec<WildfireAvMlavExceptionEntry>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "override_id", default)]
    pub override_id: Patch<String>,
    #[serde(rename = "override_loc", default)]
    pub override_loc: Patch<String>,
    #[serde(rename = "override_type", default)]
    pub override_type: Patch<String>,
    #[serde(rename = "packet_capture", default)]
    pub packet_capture: Patch<bool>,
    #[serde(rename = "rules")]
    pub rules: Vec<WildfireAvRuleBase>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "threat_exception", default)]
    pub threat_exception: Patch<Vec<WildfireAvThreatExceptionEntry>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for WildfireAvProfileResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device",
            "folder",
            "id",
            "mlav_exception",
            "name",
            "override_id",
            "override_loc",
            "override_type",
            "packet_capture",
            "rules",
            "snippet",
            "threat_exception",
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
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        if !self.mlav_exception.is_unset() {
            map.serialize_entry("mlav_exception", &self.mlav_exception)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.override_id.is_unset() {
            map.serialize_entry("override_id", &self.override_id)?;
        }
        if !self.override_loc.is_unset() {
            map.serialize_entry("override_loc", &self.override_loc)?;
        }
        if !self.override_type.is_unset() {
            map.serialize_entry("override_type", &self.override_type)?;
        }
        if !self.packet_capture.is_unset() {
            map.serialize_entry("packet_capture", &self.packet_capture)?;
        }
        map.serialize_entry("rules", &self.rules)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.threat_exception.is_unset() {
            map.serialize_entry("threat_exception", &self.threat_exception)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl WildfireAvProfileResponseModel {
    pub fn builder() -> WildfireAvProfileResponseModelBuilder {
        <WildfireAvProfileResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct WildfireAvProfileResponseModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    mlav_exception: Patch<Vec<WildfireAvMlavExceptionEntry>>,
    name: Option<String>,
    override_id: Patch<String>,
    override_loc: Patch<String>,
    override_type: Patch<String>,
    packet_capture: Patch<bool>,
    rules: Option<Vec<WildfireAvRuleBase>>,
    snippet: Patch<String>,
    threat_exception: Patch<Vec<WildfireAvThreatExceptionEntry>>,
    extensions: Extensions<JsonValue>,
}
impl WildfireAvProfileResponseModelBuilder {
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn mlav_exception(mut self, value: Patch<Vec<WildfireAvMlavExceptionEntry>>) -> Self {
        self.mlav_exception = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn override_id(mut self, value: Patch<String>) -> Self {
        self.override_id = value;
        self
    }
    pub fn override_loc(mut self, value: Patch<String>) -> Self {
        self.override_loc = value;
        self
    }
    pub fn override_type(mut self, value: Patch<String>) -> Self {
        self.override_type = value;
        self
    }
    pub fn packet_capture(mut self, value: Patch<bool>) -> Self {
        self.packet_capture = value;
        self
    }
    pub fn rules(mut self, value: Vec<WildfireAvRuleBase>) -> Self {
        self.rules = Some(value);
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn threat_exception(mut self, value: Patch<Vec<WildfireAvThreatExceptionEntry>>) -> Self {
        self.threat_exception = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<WildfireAvProfileResponseModel> {
        Ok(WildfireAvProfileResponseModel {
            description: self.description,
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            mlav_exception: self.mlav_exception,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            override_id: self.override_id,
            override_loc: self.override_loc,
            override_type: self.override_type,
            packet_capture: self.packet_capture,
            rules: self
                .rules
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            threat_exception: self.threat_exception,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for WildfireAvProfileResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WildfireAvProfileResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for WildfireAvProfileResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WildfireAvProfileResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.wildfire_antivirus_profiles.WildfireAvProfileUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct WildfireAvProfileUpdateModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "mlav_exception", default)]
    pub mlav_exception: Patch<Vec<WildfireAvMlavExceptionEntry>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "packet_capture", default)]
    pub packet_capture: Patch<bool>,
    #[serde(rename = "rules")]
    pub rules: Vec<WildfireAvRuleBase>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "threat_exception", default)]
    pub threat_exception: Patch<Vec<WildfireAvThreatExceptionEntry>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for WildfireAvProfileUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device",
            "folder",
            "id",
            "mlav_exception",
            "name",
            "packet_capture",
            "rules",
            "snippet",
            "threat_exception",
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
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        if !self.mlav_exception.is_unset() {
            map.serialize_entry("mlav_exception", &self.mlav_exception)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.packet_capture.is_unset() {
            map.serialize_entry("packet_capture", &self.packet_capture)?;
        }
        map.serialize_entry("rules", &self.rules)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.threat_exception.is_unset() {
            map.serialize_entry("threat_exception", &self.threat_exception)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl WildfireAvProfileUpdateModel {
    pub fn builder() -> WildfireAvProfileUpdateModelBuilder {
        <WildfireAvProfileUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct WildfireAvProfileUpdateModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    mlav_exception: Patch<Vec<WildfireAvMlavExceptionEntry>>,
    name: Option<String>,
    packet_capture: Patch<bool>,
    rules: Option<Vec<WildfireAvRuleBase>>,
    snippet: Patch<String>,
    threat_exception: Patch<Vec<WildfireAvThreatExceptionEntry>>,
    extensions: Extensions<JsonValue>,
}
impl WildfireAvProfileUpdateModelBuilder {
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn mlav_exception(mut self, value: Patch<Vec<WildfireAvMlavExceptionEntry>>) -> Self {
        self.mlav_exception = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn packet_capture(mut self, value: Patch<bool>) -> Self {
        self.packet_capture = value;
        self
    }
    pub fn rules(mut self, value: Vec<WildfireAvRuleBase>) -> Self {
        self.rules = Some(value);
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn threat_exception(mut self, value: Patch<Vec<WildfireAvThreatExceptionEntry>>) -> Self {
        self.threat_exception = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<WildfireAvProfileUpdateModel> {
        Ok(WildfireAvProfileUpdateModel {
            description: self.description,
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            mlav_exception: self.mlav_exception,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            packet_capture: self.packet_capture,
            rules: self
                .rules
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            threat_exception: self.threat_exception,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for WildfireAvProfileUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WildfireAvProfileUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for WildfireAvProfileUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WildfireAvProfileUpdateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.wildfire_antivirus_profiles.WildfireAvRuleBase`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct WildfireAvRuleBase {
    #[serde(rename = "analysis", default)]
    pub analysis: Patch<WildfireAvAnalysis>,
    #[serde(rename = "application", default)]
    pub application: Optional<Vec<String>>,
    #[serde(rename = "direction")]
    pub direction: WildfireAvDirection,
    #[serde(rename = "file_type", default)]
    pub file_type: Optional<Vec<String>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for WildfireAvRuleBase {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["analysis", "application", "direction", "file_type", "name"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.analysis.is_unset() {
            map.serialize_entry("analysis", &self.analysis)?;
        }
        if !self.application.is_unset() {
            map.serialize_entry("application", &self.application)?;
        }
        map.serialize_entry("direction", &self.direction)?;
        if !self.file_type.is_unset() {
            map.serialize_entry("file_type", &self.file_type)?;
        }
        map.serialize_entry("name", &self.name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl WildfireAvRuleBase {
    pub fn builder() -> WildfireAvRuleBaseBuilder {
        <WildfireAvRuleBaseBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct WildfireAvRuleBaseBuilder {
    analysis: Patch<WildfireAvAnalysis>,
    application: Optional<Vec<String>>,
    direction: Option<WildfireAvDirection>,
    file_type: Optional<Vec<String>>,
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl WildfireAvRuleBaseBuilder {
    pub fn analysis(mut self, value: Patch<WildfireAvAnalysis>) -> Self {
        self.analysis = value;
        self
    }
    pub fn application(mut self, value: Optional<Vec<String>>) -> Self {
        self.application = value;
        self
    }
    pub fn direction(mut self, value: WildfireAvDirection) -> Self {
        self.direction = Some(value);
        self
    }
    pub fn file_type(mut self, value: Optional<Vec<String>>) -> Self {
        self.file_type = value;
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
    pub fn build(self) -> crate::Result<WildfireAvRuleBase> {
        Ok(WildfireAvRuleBase {
            analysis: self.analysis,
            application: self.application,
            direction: self
                .direction
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            file_type: self.file_type,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for WildfireAvRuleBaseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WildfireAvRuleBaseBuilder([REDACTED])")
    }
}
impl fmt::Debug for WildfireAvRuleBase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WildfireAvRuleBase([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.wildfire_antivirus_profiles.WildfireAvThreatExceptionEntry`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct WildfireAvThreatExceptionEntry {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "notes", default)]
    pub notes: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for WildfireAvThreatExceptionEntry {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "notes"];
        if self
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
        if !self.notes.is_unset() {
            map.serialize_entry("notes", &self.notes)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl WildfireAvThreatExceptionEntry {
    pub fn builder() -> WildfireAvThreatExceptionEntryBuilder {
        <WildfireAvThreatExceptionEntryBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct WildfireAvThreatExceptionEntryBuilder {
    name: Option<String>,
    notes: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl WildfireAvThreatExceptionEntryBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn notes(mut self, value: Patch<String>) -> Self {
        self.notes = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<WildfireAvThreatExceptionEntry> {
        Ok(WildfireAvThreatExceptionEntry {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            notes: self.notes,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for WildfireAvThreatExceptionEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WildfireAvThreatExceptionEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for WildfireAvThreatExceptionEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WildfireAvThreatExceptionEntry([REDACTED])")
    }
}
