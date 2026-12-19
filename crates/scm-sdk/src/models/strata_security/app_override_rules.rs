//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.security.app_override_rules`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.security.app_override_rules.AppOverrideRuleMoveDestination`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AppOverrideRuleMoveDestination {
    Top,
    Bottom,
    Before,
    After,
    Unknown(String),
}
impl AppOverrideRuleMoveDestination {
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
impl Serialize for AppOverrideRuleMoveDestination {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for AppOverrideRuleMoveDestination {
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
impl fmt::Debug for AppOverrideRuleMoveDestination {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AppOverrideRuleMoveDestination([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.security.app_override_rules.AppOverrideRuleProtocol`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AppOverrideRuleProtocol {
    Tcp,
    Udp,
    Unknown(String),
}
impl AppOverrideRuleProtocol {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Tcp => "tcp",
            Self::Udp => "udp",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for AppOverrideRuleProtocol {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for AppOverrideRuleProtocol {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "tcp" => Self::Tcp,
            "udp" => Self::Udp,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for AppOverrideRuleProtocol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AppOverrideRuleProtocol([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.security.app_override_rules.AppOverrideRuleRulebase`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AppOverrideRuleRulebase {
    Pre,
    Post,
    Unknown(String),
}
impl AppOverrideRuleRulebase {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Pre => "pre",
            Self::Post => "post",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for AppOverrideRuleRulebase {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for AppOverrideRuleRulebase {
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
impl fmt::Debug for AppOverrideRuleRulebase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AppOverrideRuleRulebase([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.app_override_rules.AppOverrideRuleBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AppOverrideRuleBaseModel {
    #[serde(rename = "application")]
    pub application: String,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "destination", default)]
    pub destination: Optional<Vec<String>>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "disabled", default)]
    pub disabled: Patch<bool>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "from", default)]
    pub from: Optional<Vec<String>>,
    #[serde(rename = "group_tag", default)]
    pub group_tag: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "negate_destination", default)]
    pub negate_destination: Patch<bool>,
    #[serde(rename = "negate_source", default)]
    pub negate_source: Patch<bool>,
    #[serde(rename = "port")]
    pub port: String,
    #[serde(rename = "protocol")]
    pub protocol: AppOverrideRuleProtocol,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "source", default)]
    pub source: Optional<Vec<String>>,
    #[serde(rename = "tag", default)]
    pub tag: Patch<Vec<String>>,
    #[serde(rename = "to", default)]
    pub to: Optional<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AppOverrideRuleBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "application",
            "description",
            "destination",
            "device",
            "disabled",
            "folder",
            "from",
            "group_tag",
            "name",
            "negate_destination",
            "negate_source",
            "port",
            "protocol",
            "snippet",
            "source",
            "tag",
            "to",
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
        map.serialize_entry("application", &self.application)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.destination.is_unset() {
            map.serialize_entry("destination", &self.destination)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.disabled.is_unset() {
            map.serialize_entry("disabled", &self.disabled)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.from.is_unset() {
            map.serialize_entry("from", &self.from)?;
        }
        if !self.group_tag.is_unset() {
            map.serialize_entry("group_tag", &self.group_tag)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.negate_destination.is_unset() {
            map.serialize_entry("negate_destination", &self.negate_destination)?;
        }
        if !self.negate_source.is_unset() {
            map.serialize_entry("negate_source", &self.negate_source)?;
        }
        map.serialize_entry("port", &self.port)?;
        map.serialize_entry("protocol", &self.protocol)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.source.is_unset() {
            map.serialize_entry("source", &self.source)?;
        }
        if !self.tag.is_unset() {
            map.serialize_entry("tag", &self.tag)?;
        }
        if !self.to.is_unset() {
            map.serialize_entry("to", &self.to)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AppOverrideRuleBaseModel {
    pub fn builder() -> AppOverrideRuleBaseModelBuilder {
        <AppOverrideRuleBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AppOverrideRuleBaseModelBuilder {
    application: Option<String>,
    description: Patch<String>,
    destination: Optional<Vec<String>>,
    device: Patch<String>,
    disabled: Patch<bool>,
    folder: Patch<String>,
    from: Optional<Vec<String>>,
    group_tag: Patch<String>,
    name: Option<String>,
    negate_destination: Patch<bool>,
    negate_source: Patch<bool>,
    port: Option<String>,
    protocol: Option<AppOverrideRuleProtocol>,
    snippet: Patch<String>,
    source: Optional<Vec<String>>,
    tag: Patch<Vec<String>>,
    to: Optional<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl AppOverrideRuleBaseModelBuilder {
    pub fn application(mut self, value: String) -> Self {
        self.application = Some(value);
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn destination(mut self, value: Optional<Vec<String>>) -> Self {
        self.destination = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn disabled(mut self, value: Patch<bool>) -> Self {
        self.disabled = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn from(mut self, value: Optional<Vec<String>>) -> Self {
        self.from = value;
        self
    }
    pub fn group_tag(mut self, value: Patch<String>) -> Self {
        self.group_tag = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn negate_destination(mut self, value: Patch<bool>) -> Self {
        self.negate_destination = value;
        self
    }
    pub fn negate_source(mut self, value: Patch<bool>) -> Self {
        self.negate_source = value;
        self
    }
    pub fn port(mut self, value: String) -> Self {
        self.port = Some(value);
        self
    }
    pub fn protocol(mut self, value: AppOverrideRuleProtocol) -> Self {
        self.protocol = Some(value);
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn source(mut self, value: Optional<Vec<String>>) -> Self {
        self.source = value;
        self
    }
    pub fn tag(mut self, value: Patch<Vec<String>>) -> Self {
        self.tag = value;
        self
    }
    pub fn to(mut self, value: Optional<Vec<String>>) -> Self {
        self.to = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AppOverrideRuleBaseModel> {
        Ok(AppOverrideRuleBaseModel {
            application: self
                .application
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            destination: self.destination,
            device: self.device,
            disabled: self.disabled,
            folder: self.folder,
            from: self.from,
            group_tag: self.group_tag,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            negate_destination: self.negate_destination,
            negate_source: self.negate_source,
            port: self
                .port
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            protocol: self
                .protocol
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            source: self.source,
            tag: self.tag,
            to: self.to,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AppOverrideRuleBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AppOverrideRuleBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AppOverrideRuleBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AppOverrideRuleBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.app_override_rules.AppOverrideRuleCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AppOverrideRuleCreateModel {
    #[serde(rename = "application")]
    pub application: String,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "destination", default)]
    pub destination: Optional<Vec<String>>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "disabled", default)]
    pub disabled: Patch<bool>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "from", default)]
    pub from: Optional<Vec<String>>,
    #[serde(rename = "group_tag", default)]
    pub group_tag: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "negate_destination", default)]
    pub negate_destination: Patch<bool>,
    #[serde(rename = "negate_source", default)]
    pub negate_source: Patch<bool>,
    #[serde(rename = "port")]
    pub port: String,
    #[serde(rename = "protocol")]
    pub protocol: AppOverrideRuleProtocol,
    #[serde(rename = "rulebase", default)]
    pub rulebase: Patch<AppOverrideRuleRulebase>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "source", default)]
    pub source: Optional<Vec<String>>,
    #[serde(rename = "tag", default)]
    pub tag: Patch<Vec<String>>,
    #[serde(rename = "to", default)]
    pub to: Optional<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AppOverrideRuleCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "application",
            "description",
            "destination",
            "device",
            "disabled",
            "folder",
            "from",
            "group_tag",
            "name",
            "negate_destination",
            "negate_source",
            "port",
            "protocol",
            "rulebase",
            "snippet",
            "source",
            "tag",
            "to",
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
        map.serialize_entry("application", &self.application)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.destination.is_unset() {
            map.serialize_entry("destination", &self.destination)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.disabled.is_unset() {
            map.serialize_entry("disabled", &self.disabled)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.from.is_unset() {
            map.serialize_entry("from", &self.from)?;
        }
        if !self.group_tag.is_unset() {
            map.serialize_entry("group_tag", &self.group_tag)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.negate_destination.is_unset() {
            map.serialize_entry("negate_destination", &self.negate_destination)?;
        }
        if !self.negate_source.is_unset() {
            map.serialize_entry("negate_source", &self.negate_source)?;
        }
        map.serialize_entry("port", &self.port)?;
        map.serialize_entry("protocol", &self.protocol)?;
        if !self.rulebase.is_unset() {
            map.serialize_entry("rulebase", &self.rulebase)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.source.is_unset() {
            map.serialize_entry("source", &self.source)?;
        }
        if !self.tag.is_unset() {
            map.serialize_entry("tag", &self.tag)?;
        }
        if !self.to.is_unset() {
            map.serialize_entry("to", &self.to)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AppOverrideRuleCreateModel {
    pub fn builder() -> AppOverrideRuleCreateModelBuilder {
        <AppOverrideRuleCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AppOverrideRuleCreateModelBuilder {
    application: Option<String>,
    description: Patch<String>,
    destination: Optional<Vec<String>>,
    device: Patch<String>,
    disabled: Patch<bool>,
    folder: Patch<String>,
    from: Optional<Vec<String>>,
    group_tag: Patch<String>,
    name: Option<String>,
    negate_destination: Patch<bool>,
    negate_source: Patch<bool>,
    port: Option<String>,
    protocol: Option<AppOverrideRuleProtocol>,
    rulebase: Patch<AppOverrideRuleRulebase>,
    snippet: Patch<String>,
    source: Optional<Vec<String>>,
    tag: Patch<Vec<String>>,
    to: Optional<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl AppOverrideRuleCreateModelBuilder {
    pub fn application(mut self, value: String) -> Self {
        self.application = Some(value);
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn destination(mut self, value: Optional<Vec<String>>) -> Self {
        self.destination = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn disabled(mut self, value: Patch<bool>) -> Self {
        self.disabled = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn from(mut self, value: Optional<Vec<String>>) -> Self {
        self.from = value;
        self
    }
    pub fn group_tag(mut self, value: Patch<String>) -> Self {
        self.group_tag = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn negate_destination(mut self, value: Patch<bool>) -> Self {
        self.negate_destination = value;
        self
    }
    pub fn negate_source(mut self, value: Patch<bool>) -> Self {
        self.negate_source = value;
        self
    }
    pub fn port(mut self, value: String) -> Self {
        self.port = Some(value);
        self
    }
    pub fn protocol(mut self, value: AppOverrideRuleProtocol) -> Self {
        self.protocol = Some(value);
        self
    }
    pub fn rulebase(mut self, value: Patch<AppOverrideRuleRulebase>) -> Self {
        self.rulebase = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn source(mut self, value: Optional<Vec<String>>) -> Self {
        self.source = value;
        self
    }
    pub fn tag(mut self, value: Patch<Vec<String>>) -> Self {
        self.tag = value;
        self
    }
    pub fn to(mut self, value: Optional<Vec<String>>) -> Self {
        self.to = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AppOverrideRuleCreateModel> {
        Ok(AppOverrideRuleCreateModel {
            application: self
                .application
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            destination: self.destination,
            device: self.device,
            disabled: self.disabled,
            folder: self.folder,
            from: self.from,
            group_tag: self.group_tag,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            negate_destination: self.negate_destination,
            negate_source: self.negate_source,
            port: self
                .port
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            protocol: self
                .protocol
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rulebase: self.rulebase,
            snippet: self.snippet,
            source: self.source,
            tag: self.tag,
            to: self.to,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AppOverrideRuleCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AppOverrideRuleCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AppOverrideRuleCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AppOverrideRuleCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.app_override_rules.AppOverrideRuleMoveModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AppOverrideRuleMoveModel {
    #[serde(rename = "destination")]
    pub destination: AppOverrideRuleMoveDestination,
    #[serde(rename = "destination_rule", default)]
    pub destination_rule: Patch<String>,
    #[serde(rename = "rulebase")]
    pub rulebase: AppOverrideRuleRulebase,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AppOverrideRuleMoveModel {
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
impl AppOverrideRuleMoveModel {
    pub fn builder() -> AppOverrideRuleMoveModelBuilder {
        <AppOverrideRuleMoveModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AppOverrideRuleMoveModelBuilder {
    destination: Option<AppOverrideRuleMoveDestination>,
    destination_rule: Patch<String>,
    rulebase: Option<AppOverrideRuleRulebase>,
    extensions: Extensions<JsonValue>,
}
impl AppOverrideRuleMoveModelBuilder {
    pub fn destination(mut self, value: AppOverrideRuleMoveDestination) -> Self {
        self.destination = Some(value);
        self
    }
    pub fn destination_rule(mut self, value: Patch<String>) -> Self {
        self.destination_rule = value;
        self
    }
    pub fn rulebase(mut self, value: AppOverrideRuleRulebase) -> Self {
        self.rulebase = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AppOverrideRuleMoveModel> {
        Ok(AppOverrideRuleMoveModel {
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
impl fmt::Debug for AppOverrideRuleMoveModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AppOverrideRuleMoveModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AppOverrideRuleMoveModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AppOverrideRuleMoveModel([REDACTED])")
    }
}

/// Native typed union derived from pan-scm-sdk 0.15.1 (`scm.models.security.app_override_rules.AppOverrideRuleResponseModel.device`).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum AppOverrideRuleResponseModelDevice {
    Map(TypedMap<JsonValue>),
    String(String),
    Unknown(JsonValue),
}
impl fmt::Debug for AppOverrideRuleResponseModelDevice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AppOverrideRuleResponseModelDevice([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.app_override_rules.AppOverrideRuleResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AppOverrideRuleResponseModel {
    #[serde(rename = "application", default)]
    pub application: Patch<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "destination", default)]
    pub destination: Optional<Vec<String>>,
    #[serde(rename = "device", default)]
    pub device: Patch<AppOverrideRuleResponseModelDevice>,
    #[serde(rename = "disabled", default)]
    pub disabled: Patch<bool>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "from", default)]
    pub from: Optional<Vec<String>>,
    #[serde(rename = "group_tag", default)]
    pub group_tag: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "negate_destination", default)]
    pub negate_destination: Patch<bool>,
    #[serde(rename = "negate_source", default)]
    pub negate_source: Patch<bool>,
    #[serde(rename = "port", default)]
    pub port: Patch<String>,
    #[serde(rename = "protocol", default)]
    pub protocol: Patch<AppOverrideRuleProtocol>,
    #[serde(rename = "rulebase", default)]
    pub rulebase: Patch<AppOverrideRuleRulebase>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "source", default)]
    pub source: Optional<Vec<String>>,
    #[serde(rename = "tag", default)]
    pub tag: Patch<Vec<String>>,
    #[serde(rename = "to", default)]
    pub to: Optional<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AppOverrideRuleResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "application",
            "description",
            "destination",
            "device",
            "disabled",
            "folder",
            "from",
            "group_tag",
            "id",
            "name",
            "negate_destination",
            "negate_source",
            "port",
            "protocol",
            "rulebase",
            "snippet",
            "source",
            "tag",
            "to",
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
        if !self.application.is_unset() {
            map.serialize_entry("application", &self.application)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.destination.is_unset() {
            map.serialize_entry("destination", &self.destination)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.disabled.is_unset() {
            map.serialize_entry("disabled", &self.disabled)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.from.is_unset() {
            map.serialize_entry("from", &self.from)?;
        }
        if !self.group_tag.is_unset() {
            map.serialize_entry("group_tag", &self.group_tag)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        if !self.negate_destination.is_unset() {
            map.serialize_entry("negate_destination", &self.negate_destination)?;
        }
        if !self.negate_source.is_unset() {
            map.serialize_entry("negate_source", &self.negate_source)?;
        }
        if !self.port.is_unset() {
            map.serialize_entry("port", &self.port)?;
        }
        if !self.protocol.is_unset() {
            map.serialize_entry("protocol", &self.protocol)?;
        }
        if !self.rulebase.is_unset() {
            map.serialize_entry("rulebase", &self.rulebase)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.source.is_unset() {
            map.serialize_entry("source", &self.source)?;
        }
        if !self.tag.is_unset() {
            map.serialize_entry("tag", &self.tag)?;
        }
        if !self.to.is_unset() {
            map.serialize_entry("to", &self.to)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AppOverrideRuleResponseModel {
    pub fn builder() -> AppOverrideRuleResponseModelBuilder {
        <AppOverrideRuleResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AppOverrideRuleResponseModelBuilder {
    application: Patch<String>,
    description: Patch<String>,
    destination: Optional<Vec<String>>,
    device: Patch<AppOverrideRuleResponseModelDevice>,
    disabled: Patch<bool>,
    folder: Patch<String>,
    from: Optional<Vec<String>>,
    group_tag: Patch<String>,
    id: Option<String>,
    name: Option<String>,
    negate_destination: Patch<bool>,
    negate_source: Patch<bool>,
    port: Patch<String>,
    protocol: Patch<AppOverrideRuleProtocol>,
    rulebase: Patch<AppOverrideRuleRulebase>,
    snippet: Patch<String>,
    source: Optional<Vec<String>>,
    tag: Patch<Vec<String>>,
    to: Optional<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl AppOverrideRuleResponseModelBuilder {
    pub fn application(mut self, value: Patch<String>) -> Self {
        self.application = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn destination(mut self, value: Optional<Vec<String>>) -> Self {
        self.destination = value;
        self
    }
    pub fn device(mut self, value: Patch<AppOverrideRuleResponseModelDevice>) -> Self {
        self.device = value;
        self
    }
    pub fn disabled(mut self, value: Patch<bool>) -> Self {
        self.disabled = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn from(mut self, value: Optional<Vec<String>>) -> Self {
        self.from = value;
        self
    }
    pub fn group_tag(mut self, value: Patch<String>) -> Self {
        self.group_tag = value;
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
    pub fn negate_destination(mut self, value: Patch<bool>) -> Self {
        self.negate_destination = value;
        self
    }
    pub fn negate_source(mut self, value: Patch<bool>) -> Self {
        self.negate_source = value;
        self
    }
    pub fn port(mut self, value: Patch<String>) -> Self {
        self.port = value;
        self
    }
    pub fn protocol(mut self, value: Patch<AppOverrideRuleProtocol>) -> Self {
        self.protocol = value;
        self
    }
    pub fn rulebase(mut self, value: Patch<AppOverrideRuleRulebase>) -> Self {
        self.rulebase = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn source(mut self, value: Optional<Vec<String>>) -> Self {
        self.source = value;
        self
    }
    pub fn tag(mut self, value: Patch<Vec<String>>) -> Self {
        self.tag = value;
        self
    }
    pub fn to(mut self, value: Optional<Vec<String>>) -> Self {
        self.to = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AppOverrideRuleResponseModel> {
        Ok(AppOverrideRuleResponseModel {
            application: self.application,
            description: self.description,
            destination: self.destination,
            device: self.device,
            disabled: self.disabled,
            folder: self.folder,
            from: self.from,
            group_tag: self.group_tag,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            negate_destination: self.negate_destination,
            negate_source: self.negate_source,
            port: self.port,
            protocol: self.protocol,
            rulebase: self.rulebase,
            snippet: self.snippet,
            source: self.source,
            tag: self.tag,
            to: self.to,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AppOverrideRuleResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AppOverrideRuleResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AppOverrideRuleResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AppOverrideRuleResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.app_override_rules.AppOverrideRuleUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AppOverrideRuleUpdateModel {
    #[serde(rename = "application")]
    pub application: String,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "destination", default)]
    pub destination: Optional<Vec<String>>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "disabled", default)]
    pub disabled: Patch<bool>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "from", default)]
    pub from: Optional<Vec<String>>,
    #[serde(rename = "group_tag", default)]
    pub group_tag: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "negate_destination", default)]
    pub negate_destination: Patch<bool>,
    #[serde(rename = "negate_source", default)]
    pub negate_source: Patch<bool>,
    #[serde(rename = "port")]
    pub port: String,
    #[serde(rename = "protocol")]
    pub protocol: AppOverrideRuleProtocol,
    #[serde(rename = "rulebase", default)]
    pub rulebase: Patch<AppOverrideRuleRulebase>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "source", default)]
    pub source: Optional<Vec<String>>,
    #[serde(rename = "tag", default)]
    pub tag: Patch<Vec<String>>,
    #[serde(rename = "to", default)]
    pub to: Optional<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AppOverrideRuleUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "application",
            "description",
            "destination",
            "device",
            "disabled",
            "folder",
            "from",
            "group_tag",
            "id",
            "name",
            "negate_destination",
            "negate_source",
            "port",
            "protocol",
            "rulebase",
            "snippet",
            "source",
            "tag",
            "to",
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
        map.serialize_entry("application", &self.application)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.destination.is_unset() {
            map.serialize_entry("destination", &self.destination)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.disabled.is_unset() {
            map.serialize_entry("disabled", &self.disabled)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.from.is_unset() {
            map.serialize_entry("from", &self.from)?;
        }
        if !self.group_tag.is_unset() {
            map.serialize_entry("group_tag", &self.group_tag)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        if !self.negate_destination.is_unset() {
            map.serialize_entry("negate_destination", &self.negate_destination)?;
        }
        if !self.negate_source.is_unset() {
            map.serialize_entry("negate_source", &self.negate_source)?;
        }
        map.serialize_entry("port", &self.port)?;
        map.serialize_entry("protocol", &self.protocol)?;
        if !self.rulebase.is_unset() {
            map.serialize_entry("rulebase", &self.rulebase)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.source.is_unset() {
            map.serialize_entry("source", &self.source)?;
        }
        if !self.tag.is_unset() {
            map.serialize_entry("tag", &self.tag)?;
        }
        if !self.to.is_unset() {
            map.serialize_entry("to", &self.to)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AppOverrideRuleUpdateModel {
    pub fn builder() -> AppOverrideRuleUpdateModelBuilder {
        <AppOverrideRuleUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AppOverrideRuleUpdateModelBuilder {
    application: Option<String>,
    description: Patch<String>,
    destination: Optional<Vec<String>>,
    device: Patch<String>,
    disabled: Patch<bool>,
    folder: Patch<String>,
    from: Optional<Vec<String>>,
    group_tag: Patch<String>,
    id: Option<String>,
    name: Option<String>,
    negate_destination: Patch<bool>,
    negate_source: Patch<bool>,
    port: Option<String>,
    protocol: Option<AppOverrideRuleProtocol>,
    rulebase: Patch<AppOverrideRuleRulebase>,
    snippet: Patch<String>,
    source: Optional<Vec<String>>,
    tag: Patch<Vec<String>>,
    to: Optional<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl AppOverrideRuleUpdateModelBuilder {
    pub fn application(mut self, value: String) -> Self {
        self.application = Some(value);
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn destination(mut self, value: Optional<Vec<String>>) -> Self {
        self.destination = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn disabled(mut self, value: Patch<bool>) -> Self {
        self.disabled = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn from(mut self, value: Optional<Vec<String>>) -> Self {
        self.from = value;
        self
    }
    pub fn group_tag(mut self, value: Patch<String>) -> Self {
        self.group_tag = value;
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
    pub fn negate_destination(mut self, value: Patch<bool>) -> Self {
        self.negate_destination = value;
        self
    }
    pub fn negate_source(mut self, value: Patch<bool>) -> Self {
        self.negate_source = value;
        self
    }
    pub fn port(mut self, value: String) -> Self {
        self.port = Some(value);
        self
    }
    pub fn protocol(mut self, value: AppOverrideRuleProtocol) -> Self {
        self.protocol = Some(value);
        self
    }
    pub fn rulebase(mut self, value: Patch<AppOverrideRuleRulebase>) -> Self {
        self.rulebase = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn source(mut self, value: Optional<Vec<String>>) -> Self {
        self.source = value;
        self
    }
    pub fn tag(mut self, value: Patch<Vec<String>>) -> Self {
        self.tag = value;
        self
    }
    pub fn to(mut self, value: Optional<Vec<String>>) -> Self {
        self.to = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AppOverrideRuleUpdateModel> {
        Ok(AppOverrideRuleUpdateModel {
            application: self
                .application
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            destination: self.destination,
            device: self.device,
            disabled: self.disabled,
            folder: self.folder,
            from: self.from,
            group_tag: self.group_tag,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            negate_destination: self.negate_destination,
            negate_source: self.negate_source,
            port: self
                .port
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            protocol: self
                .protocol
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rulebase: self.rulebase,
            snippet: self.snippet,
            source: self.source,
            tag: self.tag,
            to: self.to,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AppOverrideRuleUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AppOverrideRuleUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AppOverrideRuleUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AppOverrideRuleUpdateModel([REDACTED])")
    }
}
