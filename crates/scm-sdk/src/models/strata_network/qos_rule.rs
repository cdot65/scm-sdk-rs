//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.network.qos_rule`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.network.qos_rule.QosMoveDestination`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum QosMoveDestination {
    Top,
    Bottom,
    Before,
    After,
    Unknown(String),
}
impl QosMoveDestination {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Top => "top",
            Self::Bottom => "bottom",
            Self::Before => "before",
            Self::After => "after",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for QosMoveDestination {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for QosMoveDestination {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "top" => Self::Top,
            "bottom" => Self::Bottom,
            "before" => Self::Before,
            "after" => Self::After,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for QosMoveDestination {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QosMoveDestination([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.network.qos_rule.QosRulebase`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum QosRulebase {
    Pre,
    Post,
    Unknown(String),
}
impl QosRulebase {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Pre => "pre",
            Self::Post => "post",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for QosRulebase {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for QosRulebase {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "pre" => Self::Pre,
            "post" => Self::Post,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for QosRulebase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QosRulebase([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.qos_rule.QosRuleBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct QosRuleBaseModel {
    #[serde(rename = "action", default)]
    pub action: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "dscp_tos", default)]
    pub dscp_tos: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "schedule", default)]
    pub schedule: Patch<String>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for QosRuleBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "action",
            "description",
            "device",
            "dscp_tos",
            "folder",
            "name",
            "schedule",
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
        if !self.action.is_unset() {
            map.serialize_entry("action", &self.action)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.dscp_tos.is_unset() {
            map.serialize_entry("dscp_tos", &self.dscp_tos)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.schedule.is_unset() {
            map.serialize_entry("schedule", &self.schedule)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl QosRuleBaseModel {
    pub fn builder() -> QosRuleBaseModelBuilder {
        <QosRuleBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct QosRuleBaseModelBuilder {
    action: Patch<TypedMap<JsonValue>>,
    description: Patch<String>,
    device: Patch<String>,
    dscp_tos: Patch<TypedMap<JsonValue>>,
    folder: Patch<String>,
    name: Option<String>,
    schedule: Patch<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl QosRuleBaseModelBuilder {
    pub fn action(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.action = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn dscp_tos(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.dscp_tos = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn schedule(mut self, value: Patch<String>) -> Self {
        self.schedule = value;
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
    pub fn build(self) -> crate::Result<QosRuleBaseModel> {
        Ok(QosRuleBaseModel {
            action: self.action,
            description: self.description,
            device: self.device,
            dscp_tos: self.dscp_tos,
            folder: self.folder,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            schedule: self.schedule,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for QosRuleBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QosRuleBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for QosRuleBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QosRuleBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.qos_rule.QosRuleCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct QosRuleCreateModel {
    #[serde(rename = "action", default)]
    pub action: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "dscp_tos", default)]
    pub dscp_tos: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "schedule", default)]
    pub schedule: Patch<String>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for QosRuleCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "action",
            "description",
            "device",
            "dscp_tos",
            "folder",
            "name",
            "schedule",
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
        if !self.action.is_unset() {
            map.serialize_entry("action", &self.action)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.dscp_tos.is_unset() {
            map.serialize_entry("dscp_tos", &self.dscp_tos)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.schedule.is_unset() {
            map.serialize_entry("schedule", &self.schedule)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl QosRuleCreateModel {
    pub fn builder() -> QosRuleCreateModelBuilder {
        <QosRuleCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct QosRuleCreateModelBuilder {
    action: Patch<TypedMap<JsonValue>>,
    description: Patch<String>,
    device: Patch<String>,
    dscp_tos: Patch<TypedMap<JsonValue>>,
    folder: Patch<String>,
    name: Option<String>,
    schedule: Patch<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl QosRuleCreateModelBuilder {
    pub fn action(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.action = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn dscp_tos(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.dscp_tos = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn schedule(mut self, value: Patch<String>) -> Self {
        self.schedule = value;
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
    pub fn build(self) -> crate::Result<QosRuleCreateModel> {
        Ok(QosRuleCreateModel {
            action: self.action,
            description: self.description,
            device: self.device,
            dscp_tos: self.dscp_tos,
            folder: self.folder,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            schedule: self.schedule,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for QosRuleCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QosRuleCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for QosRuleCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QosRuleCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.qos_rule.QosRuleMoveModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct QosRuleMoveModel {
    #[serde(rename = "destination")]
    pub destination: QosMoveDestination,
    #[serde(rename = "destination_rule", default)]
    pub destination_rule: Patch<String>,
    #[serde(rename = "rulebase")]
    pub rulebase: QosRulebase,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for QosRuleMoveModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["destination", "destination_rule", "rulebase"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("destination", &self.destination)?;
        if !self.destination_rule.is_unset() {
            map.serialize_entry("destination_rule", &self.destination_rule)?;
        }
        map.serialize_entry("rulebase", &self.rulebase)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl QosRuleMoveModel {
    pub fn builder() -> QosRuleMoveModelBuilder {
        <QosRuleMoveModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct QosRuleMoveModelBuilder {
    destination: Option<QosMoveDestination>,
    destination_rule: Patch<String>,
    rulebase: Option<QosRulebase>,
    extensions: Extensions<JsonValue>,
}
impl QosRuleMoveModelBuilder {
    pub fn destination(mut self, value: QosMoveDestination) -> Self {
        self.destination = Some(value);
        self
    }
    pub fn destination_rule(mut self, value: Patch<String>) -> Self {
        self.destination_rule = value;
        self
    }
    pub fn rulebase(mut self, value: QosRulebase) -> Self {
        self.rulebase = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<QosRuleMoveModel> {
        Ok(QosRuleMoveModel {
            destination: self
                .destination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            destination_rule: self.destination_rule,
            rulebase: self
                .rulebase
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for QosRuleMoveModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QosRuleMoveModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for QosRuleMoveModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QosRuleMoveModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.qos_rule.QosRuleResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct QosRuleResponseModel {
    #[serde(rename = "action", default)]
    pub action: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "dscp_tos", default)]
    pub dscp_tos: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "schedule", default)]
    pub schedule: Patch<String>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for QosRuleResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "action",
            "description",
            "device",
            "dscp_tos",
            "folder",
            "id",
            "name",
            "schedule",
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
        if !self.action.is_unset() {
            map.serialize_entry("action", &self.action)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.dscp_tos.is_unset() {
            map.serialize_entry("dscp_tos", &self.dscp_tos)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        if !self.schedule.is_unset() {
            map.serialize_entry("schedule", &self.schedule)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl QosRuleResponseModel {
    pub fn builder() -> QosRuleResponseModelBuilder {
        <QosRuleResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct QosRuleResponseModelBuilder {
    action: Patch<TypedMap<JsonValue>>,
    description: Patch<String>,
    device: Patch<String>,
    dscp_tos: Patch<TypedMap<JsonValue>>,
    folder: Patch<String>,
    id: Option<String>,
    name: Option<String>,
    schedule: Patch<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl QosRuleResponseModelBuilder {
    pub fn action(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.action = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn dscp_tos(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.dscp_tos = value;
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
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn schedule(mut self, value: Patch<String>) -> Self {
        self.schedule = value;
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
    pub fn build(self) -> crate::Result<QosRuleResponseModel> {
        Ok(QosRuleResponseModel {
            action: self.action,
            description: self.description,
            device: self.device,
            dscp_tos: self.dscp_tos,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            schedule: self.schedule,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for QosRuleResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QosRuleResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for QosRuleResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QosRuleResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.qos_rule.QosRuleUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct QosRuleUpdateModel {
    #[serde(rename = "action", default)]
    pub action: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "dscp_tos", default)]
    pub dscp_tos: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "schedule", default)]
    pub schedule: Patch<String>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for QosRuleUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "action",
            "description",
            "device",
            "dscp_tos",
            "folder",
            "id",
            "name",
            "schedule",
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
        if !self.action.is_unset() {
            map.serialize_entry("action", &self.action)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.dscp_tos.is_unset() {
            map.serialize_entry("dscp_tos", &self.dscp_tos)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        if !self.schedule.is_unset() {
            map.serialize_entry("schedule", &self.schedule)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl QosRuleUpdateModel {
    pub fn builder() -> QosRuleUpdateModelBuilder {
        <QosRuleUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct QosRuleUpdateModelBuilder {
    action: Patch<TypedMap<JsonValue>>,
    description: Patch<String>,
    device: Patch<String>,
    dscp_tos: Patch<TypedMap<JsonValue>>,
    folder: Patch<String>,
    id: Option<String>,
    name: Option<String>,
    schedule: Patch<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl QosRuleUpdateModelBuilder {
    pub fn action(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.action = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn dscp_tos(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.dscp_tos = value;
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
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn schedule(mut self, value: Patch<String>) -> Self {
        self.schedule = value;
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
    pub fn build(self) -> crate::Result<QosRuleUpdateModel> {
        Ok(QosRuleUpdateModel {
            action: self.action,
            description: self.description,
            device: self.device,
            dscp_tos: self.dscp_tos,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            schedule: self.schedule,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for QosRuleUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QosRuleUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for QosRuleUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QosRuleUpdateModel([REDACTED])")
    }
}
