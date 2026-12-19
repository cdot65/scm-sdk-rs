//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.objects.log_forwarding_profile`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.log_forwarding_profile.LogForwardingProfileBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct LogForwardingProfileBaseModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "enhanced_application_logging", default)]
    pub enhanced_application_logging: Patch<bool>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "match_list", default)]
    pub match_list: Patch<Vec<MatchListItem>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for LogForwardingProfileBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device",
            "enhanced_application_logging",
            "folder",
            "match_list",
            "name",
            "snippet",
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
        if !self.enhanced_application_logging.is_unset() {
            map.serialize_entry(
                "enhanced_application_logging",
                &self.enhanced_application_logging,
            )?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.match_list.is_unset() {
            map.serialize_entry("match_list", &self.match_list)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl LogForwardingProfileBaseModel {
    pub fn builder() -> LogForwardingProfileBaseModelBuilder {
        <LogForwardingProfileBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct LogForwardingProfileBaseModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    enhanced_application_logging: Patch<bool>,
    folder: Patch<String>,
    match_list: Patch<Vec<MatchListItem>>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl LogForwardingProfileBaseModelBuilder {
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn enhanced_application_logging(mut self, value: Patch<bool>) -> Self {
        self.enhanced_application_logging = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn match_list(mut self, value: Patch<Vec<MatchListItem>>) -> Self {
        self.match_list = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<LogForwardingProfileBaseModel> {
        Ok(LogForwardingProfileBaseModel {
            description: self.description,
            device: self.device,
            enhanced_application_logging: self.enhanced_application_logging,
            folder: self.folder,
            match_list: self.match_list,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for LogForwardingProfileBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LogForwardingProfileBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for LogForwardingProfileBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LogForwardingProfileBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.log_forwarding_profile.LogForwardingProfileCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct LogForwardingProfileCreateModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "enhanced_application_logging", default)]
    pub enhanced_application_logging: Patch<bool>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "match_list", default)]
    pub match_list: Patch<Vec<MatchListItem>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for LogForwardingProfileCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device",
            "enhanced_application_logging",
            "folder",
            "match_list",
            "name",
            "snippet",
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
        if !self.enhanced_application_logging.is_unset() {
            map.serialize_entry(
                "enhanced_application_logging",
                &self.enhanced_application_logging,
            )?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.match_list.is_unset() {
            map.serialize_entry("match_list", &self.match_list)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl LogForwardingProfileCreateModel {
    pub fn builder() -> LogForwardingProfileCreateModelBuilder {
        <LogForwardingProfileCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct LogForwardingProfileCreateModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    enhanced_application_logging: Patch<bool>,
    folder: Patch<String>,
    match_list: Patch<Vec<MatchListItem>>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl LogForwardingProfileCreateModelBuilder {
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn enhanced_application_logging(mut self, value: Patch<bool>) -> Self {
        self.enhanced_application_logging = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn match_list(mut self, value: Patch<Vec<MatchListItem>>) -> Self {
        self.match_list = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<LogForwardingProfileCreateModel> {
        Ok(LogForwardingProfileCreateModel {
            description: self.description,
            device: self.device,
            enhanced_application_logging: self.enhanced_application_logging,
            folder: self.folder,
            match_list: self.match_list,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for LogForwardingProfileCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LogForwardingProfileCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for LogForwardingProfileCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LogForwardingProfileCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.log_forwarding_profile.LogForwardingProfileResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct LogForwardingProfileResponseModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "enhanced_application_logging", default)]
    pub enhanced_application_logging: Patch<bool>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "match_list", default)]
    pub match_list: Patch<Vec<MatchListItem>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for LogForwardingProfileResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device",
            "enhanced_application_logging",
            "folder",
            "id",
            "match_list",
            "name",
            "snippet",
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
        if !self.enhanced_application_logging.is_unset() {
            map.serialize_entry(
                "enhanced_application_logging",
                &self.enhanced_application_logging,
            )?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        if !self.match_list.is_unset() {
            map.serialize_entry("match_list", &self.match_list)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl LogForwardingProfileResponseModel {
    pub fn builder() -> LogForwardingProfileResponseModelBuilder {
        <LogForwardingProfileResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct LogForwardingProfileResponseModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    enhanced_application_logging: Patch<bool>,
    folder: Patch<String>,
    id: Patch<String>,
    match_list: Patch<Vec<MatchListItem>>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl LogForwardingProfileResponseModelBuilder {
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn enhanced_application_logging(mut self, value: Patch<bool>) -> Self {
        self.enhanced_application_logging = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn id(mut self, value: Patch<String>) -> Self {
        self.id = value;
        self
    }
    pub fn match_list(mut self, value: Patch<Vec<MatchListItem>>) -> Self {
        self.match_list = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<LogForwardingProfileResponseModel> {
        Ok(LogForwardingProfileResponseModel {
            description: self.description,
            device: self.device,
            enhanced_application_logging: self.enhanced_application_logging,
            folder: self.folder,
            id: self.id,
            match_list: self.match_list,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for LogForwardingProfileResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LogForwardingProfileResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for LogForwardingProfileResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LogForwardingProfileResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.log_forwarding_profile.LogForwardingProfileUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct LogForwardingProfileUpdateModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "enhanced_application_logging", default)]
    pub enhanced_application_logging: Patch<bool>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "match_list", default)]
    pub match_list: Patch<Vec<MatchListItem>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for LogForwardingProfileUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device",
            "enhanced_application_logging",
            "folder",
            "id",
            "match_list",
            "name",
            "snippet",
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
        if !self.enhanced_application_logging.is_unset() {
            map.serialize_entry(
                "enhanced_application_logging",
                &self.enhanced_application_logging,
            )?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        if !self.match_list.is_unset() {
            map.serialize_entry("match_list", &self.match_list)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl LogForwardingProfileUpdateModel {
    pub fn builder() -> LogForwardingProfileUpdateModelBuilder {
        <LogForwardingProfileUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct LogForwardingProfileUpdateModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    enhanced_application_logging: Patch<bool>,
    folder: Patch<String>,
    id: Option<String>,
    match_list: Patch<Vec<MatchListItem>>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl LogForwardingProfileUpdateModelBuilder {
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn enhanced_application_logging(mut self, value: Patch<bool>) -> Self {
        self.enhanced_application_logging = value;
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
    pub fn match_list(mut self, value: Patch<Vec<MatchListItem>>) -> Self {
        self.match_list = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<LogForwardingProfileUpdateModel> {
        Ok(LogForwardingProfileUpdateModel {
            description: self.description,
            device: self.device,
            enhanced_application_logging: self.enhanced_application_logging,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            match_list: self.match_list,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for LogForwardingProfileUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LogForwardingProfileUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for LogForwardingProfileUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LogForwardingProfileUpdateModel([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.objects.log_forwarding_profile.MatchListItem.log_type`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum MatchListItemLogType {
    Traffic,
    Threat,
    Wildfire,
    Url,
    Data,
    Tunnel,
    Auth,
    Decryption,
    DnsSecurity,
    Unknown(String),
}
impl MatchListItemLogType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Traffic => "traffic",
            Self::Threat => "threat",
            Self::Wildfire => "wildfire",
            Self::Url => "url",
            Self::Data => "data",
            Self::Tunnel => "tunnel",
            Self::Auth => "auth",
            Self::Decryption => "decryption",
            Self::DnsSecurity => "dns-security",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for MatchListItemLogType {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for MatchListItemLogType {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "traffic" => Self::Traffic,
            "threat" => Self::Threat,
            "wildfire" => Self::Wildfire,
            "url" => Self::Url,
            "data" => Self::Data,
            "tunnel" => Self::Tunnel,
            "auth" => Self::Auth,
            "decryption" => Self::Decryption,
            "dns-security" => Self::DnsSecurity,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for MatchListItemLogType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MatchListItemLogType([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.log_forwarding_profile.MatchListItem`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct MatchListItem {
    #[serde(rename = "action_desc", default)]
    pub action_desc: Patch<String>,
    #[serde(rename = "filter", default)]
    pub filter: Patch<String>,
    #[serde(rename = "log_type")]
    pub log_type: MatchListItemLogType,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "quarantine", default)]
    pub quarantine: Patch<bool>,
    #[serde(rename = "send_http", default)]
    pub send_http: Patch<Vec<String>>,
    #[serde(rename = "send_syslog", default)]
    pub send_syslog: Patch<Vec<String>>,
    #[serde(rename = "send_to_panorama", default)]
    pub send_to_panorama: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for MatchListItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "action_desc",
            "filter",
            "log_type",
            "name",
            "quarantine",
            "send_http",
            "send_syslog",
            "send_to_panorama",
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
        if !self.action_desc.is_unset() {
            map.serialize_entry("action_desc", &self.action_desc)?;
        }
        if !self.filter.is_unset() {
            map.serialize_entry("filter", &self.filter)?;
        }
        map.serialize_entry("log_type", &self.log_type)?;
        map.serialize_entry("name", &self.name)?;
        if !self.quarantine.is_unset() {
            map.serialize_entry("quarantine", &self.quarantine)?;
        }
        if !self.send_http.is_unset() {
            map.serialize_entry("send_http", &self.send_http)?;
        }
        if !self.send_syslog.is_unset() {
            map.serialize_entry("send_syslog", &self.send_syslog)?;
        }
        if !self.send_to_panorama.is_unset() {
            map.serialize_entry("send_to_panorama", &self.send_to_panorama)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl MatchListItem {
    pub fn builder() -> MatchListItemBuilder {
        <MatchListItemBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct MatchListItemBuilder {
    action_desc: Patch<String>,
    filter: Patch<String>,
    log_type: Option<MatchListItemLogType>,
    name: Option<String>,
    quarantine: Patch<bool>,
    send_http: Patch<Vec<String>>,
    send_syslog: Patch<Vec<String>>,
    send_to_panorama: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl MatchListItemBuilder {
    pub fn action_desc(mut self, value: Patch<String>) -> Self {
        self.action_desc = value;
        self
    }
    pub fn filter(mut self, value: Patch<String>) -> Self {
        self.filter = value;
        self
    }
    pub fn log_type(mut self, value: MatchListItemLogType) -> Self {
        self.log_type = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn quarantine(mut self, value: Patch<bool>) -> Self {
        self.quarantine = value;
        self
    }
    pub fn send_http(mut self, value: Patch<Vec<String>>) -> Self {
        self.send_http = value;
        self
    }
    pub fn send_syslog(mut self, value: Patch<Vec<String>>) -> Self {
        self.send_syslog = value;
        self
    }
    pub fn send_to_panorama(mut self, value: Patch<bool>) -> Self {
        self.send_to_panorama = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<MatchListItem> {
        Ok(MatchListItem {
            action_desc: self.action_desc,
            filter: self.filter,
            log_type: self
                .log_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            quarantine: self.quarantine,
            send_http: self.send_http,
            send_syslog: self.send_syslog,
            send_to_panorama: self.send_to_panorama,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for MatchListItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MatchListItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for MatchListItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MatchListItem([REDACTED])")
    }
}
