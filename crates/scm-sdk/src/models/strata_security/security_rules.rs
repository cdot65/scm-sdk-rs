//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.security.security_rules`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.security.security_rules.SecurityRuleAction`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SecurityRuleAction {
    Allow,
    Deny,
    Drop,
    ResetClient,
    ResetServer,
    ResetBoth,
    Unknown(String),
}
impl SecurityRuleAction {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Allow => "allow",
            Self::Deny => "deny",
            Self::Drop => "drop",
            Self::ResetClient => "reset-client",
            Self::ResetServer => "reset-server",
            Self::ResetBoth => "reset-both",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for SecurityRuleAction {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for SecurityRuleAction {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "allow" => Self::Allow,
            "deny" => Self::Deny,
            "drop" => Self::Drop,
            "reset-client" => Self::ResetClient,
            "reset-server" => Self::ResetServer,
            "reset-both" => Self::ResetBoth,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for SecurityRuleAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecurityRuleAction([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.security.security_rules.SecurityRuleMoveDestination`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SecurityRuleMoveDestination {
    Top,
    Bottom,
    Before,
    After,
    Unknown(String),
}
impl SecurityRuleMoveDestination {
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
impl Serialize for SecurityRuleMoveDestination {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for SecurityRuleMoveDestination {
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
impl fmt::Debug for SecurityRuleMoveDestination {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecurityRuleMoveDestination([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.security.security_rules.SecurityRuleRulebase`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SecurityRuleRulebase {
    Pre,
    Post,
    Unknown(String),
}
impl SecurityRuleRulebase {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Pre => "pre",
            Self::Post => "post",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for SecurityRuleRulebase {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for SecurityRuleRulebase {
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
impl fmt::Debug for SecurityRuleRulebase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecurityRuleRulebase([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.security_rules.SecurityRuleBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SecurityRuleBaseModel {
    #[serde(rename = "action", default)]
    pub action: Optional<SecurityRuleAction>,
    #[serde(rename = "application", default)]
    pub application: Optional<Vec<String>>,
    #[serde(rename = "category", default)]
    pub category: Optional<Vec<String>>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "destination", default)]
    pub destination: Optional<Vec<String>>,
    #[serde(rename = "destination_hip", default)]
    pub destination_hip: Optional<Vec<String>>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "disabled", default)]
    pub disabled: Optional<bool>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "from", default)]
    pub from: Optional<Vec<String>>,
    #[serde(rename = "log_end", default)]
    pub log_end: Patch<bool>,
    #[serde(rename = "log_setting", default)]
    pub log_setting: Patch<String>,
    #[serde(rename = "log_start", default)]
    pub log_start: Patch<bool>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "negate_destination", default)]
    pub negate_destination: Optional<bool>,
    #[serde(rename = "negate_source", default)]
    pub negate_source: Optional<bool>,
    #[serde(rename = "profile_setting", default)]
    pub profile_setting: Patch<SecurityRuleProfileSetting>,
    #[serde(rename = "schedule", default)]
    pub schedule: Patch<String>,
    #[serde(rename = "service", default)]
    pub service: Optional<Vec<String>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "source", default)]
    pub source: Optional<Vec<String>>,
    #[serde(rename = "source_hip", default)]
    pub source_hip: Optional<Vec<String>>,
    #[serde(rename = "source_user", default)]
    pub source_user: Optional<Vec<String>>,
    #[serde(rename = "tag", default)]
    pub tag: Optional<Vec<String>>,
    #[serde(rename = "to", default)]
    pub to: Optional<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SecurityRuleBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "action",
            "application",
            "category",
            "description",
            "destination",
            "destination_hip",
            "device",
            "disabled",
            "folder",
            "from",
            "log_end",
            "log_setting",
            "log_start",
            "name",
            "negate_destination",
            "negate_source",
            "profile_setting",
            "schedule",
            "service",
            "snippet",
            "source",
            "source_hip",
            "source_user",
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
        if !self.action.is_unset() {
            map.serialize_entry("action", &self.action)?;
        }
        if !self.application.is_unset() {
            map.serialize_entry("application", &self.application)?;
        }
        if !self.category.is_unset() {
            map.serialize_entry("category", &self.category)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.destination.is_unset() {
            map.serialize_entry("destination", &self.destination)?;
        }
        if !self.destination_hip.is_unset() {
            map.serialize_entry("destination_hip", &self.destination_hip)?;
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
        if !self.log_end.is_unset() {
            map.serialize_entry("log_end", &self.log_end)?;
        }
        if !self.log_setting.is_unset() {
            map.serialize_entry("log_setting", &self.log_setting)?;
        }
        if !self.log_start.is_unset() {
            map.serialize_entry("log_start", &self.log_start)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.negate_destination.is_unset() {
            map.serialize_entry("negate_destination", &self.negate_destination)?;
        }
        if !self.negate_source.is_unset() {
            map.serialize_entry("negate_source", &self.negate_source)?;
        }
        if !self.profile_setting.is_unset() {
            map.serialize_entry("profile_setting", &self.profile_setting)?;
        }
        if !self.schedule.is_unset() {
            map.serialize_entry("schedule", &self.schedule)?;
        }
        if !self.service.is_unset() {
            map.serialize_entry("service", &self.service)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.source.is_unset() {
            map.serialize_entry("source", &self.source)?;
        }
        if !self.source_hip.is_unset() {
            map.serialize_entry("source_hip", &self.source_hip)?;
        }
        if !self.source_user.is_unset() {
            map.serialize_entry("source_user", &self.source_user)?;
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
impl SecurityRuleBaseModel {
    pub fn builder() -> SecurityRuleBaseModelBuilder {
        <SecurityRuleBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct SecurityRuleBaseModelBuilder {
    action: Optional<SecurityRuleAction>,
    application: Optional<Vec<String>>,
    category: Optional<Vec<String>>,
    description: Patch<String>,
    destination: Optional<Vec<String>>,
    destination_hip: Optional<Vec<String>>,
    device: Patch<String>,
    disabled: Optional<bool>,
    folder: Patch<String>,
    from: Optional<Vec<String>>,
    log_end: Patch<bool>,
    log_setting: Patch<String>,
    log_start: Patch<bool>,
    name: Option<String>,
    negate_destination: Optional<bool>,
    negate_source: Optional<bool>,
    profile_setting: Patch<SecurityRuleProfileSetting>,
    schedule: Patch<String>,
    service: Optional<Vec<String>>,
    snippet: Patch<String>,
    source: Optional<Vec<String>>,
    source_hip: Optional<Vec<String>>,
    source_user: Optional<Vec<String>>,
    tag: Optional<Vec<String>>,
    to: Optional<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl SecurityRuleBaseModelBuilder {
    pub fn action(mut self, value: Optional<SecurityRuleAction>) -> Self {
        self.action = value;
        self
    }
    pub fn application(mut self, value: Optional<Vec<String>>) -> Self {
        self.application = value;
        self
    }
    pub fn category(mut self, value: Optional<Vec<String>>) -> Self {
        self.category = value;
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
    pub fn destination_hip(mut self, value: Optional<Vec<String>>) -> Self {
        self.destination_hip = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn disabled(mut self, value: Optional<bool>) -> Self {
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
    pub fn log_end(mut self, value: Patch<bool>) -> Self {
        self.log_end = value;
        self
    }
    pub fn log_setting(mut self, value: Patch<String>) -> Self {
        self.log_setting = value;
        self
    }
    pub fn log_start(mut self, value: Patch<bool>) -> Self {
        self.log_start = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn negate_destination(mut self, value: Optional<bool>) -> Self {
        self.negate_destination = value;
        self
    }
    pub fn negate_source(mut self, value: Optional<bool>) -> Self {
        self.negate_source = value;
        self
    }
    pub fn profile_setting(mut self, value: Patch<SecurityRuleProfileSetting>) -> Self {
        self.profile_setting = value;
        self
    }
    pub fn schedule(mut self, value: Patch<String>) -> Self {
        self.schedule = value;
        self
    }
    pub fn service(mut self, value: Optional<Vec<String>>) -> Self {
        self.service = value;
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
    pub fn source_hip(mut self, value: Optional<Vec<String>>) -> Self {
        self.source_hip = value;
        self
    }
    pub fn source_user(mut self, value: Optional<Vec<String>>) -> Self {
        self.source_user = value;
        self
    }
    pub fn tag(mut self, value: Optional<Vec<String>>) -> Self {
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
    pub fn build(self) -> crate::Result<SecurityRuleBaseModel> {
        Ok(SecurityRuleBaseModel {
            action: self.action,
            application: self.application,
            category: self.category,
            description: self.description,
            destination: self.destination,
            destination_hip: self.destination_hip,
            device: self.device,
            disabled: self.disabled,
            folder: self.folder,
            from: self.from,
            log_end: self.log_end,
            log_setting: self.log_setting,
            log_start: self.log_start,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            negate_destination: self.negate_destination,
            negate_source: self.negate_source,
            profile_setting: self.profile_setting,
            schedule: self.schedule,
            service: self.service,
            snippet: self.snippet,
            source: self.source,
            source_hip: self.source_hip,
            source_user: self.source_user,
            tag: self.tag,
            to: self.to,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for SecurityRuleBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecurityRuleBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for SecurityRuleBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecurityRuleBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.security_rules.SecurityRuleCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SecurityRuleCreateModel {
    #[serde(rename = "action", default)]
    pub action: Optional<SecurityRuleAction>,
    #[serde(rename = "application", default)]
    pub application: Optional<Vec<String>>,
    #[serde(rename = "category", default)]
    pub category: Optional<Vec<String>>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "destination", default)]
    pub destination: Optional<Vec<String>>,
    #[serde(rename = "destination_hip", default)]
    pub destination_hip: Optional<Vec<String>>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "disabled", default)]
    pub disabled: Optional<bool>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "from", default)]
    pub from: Optional<Vec<String>>,
    #[serde(rename = "log_end", default)]
    pub log_end: Patch<bool>,
    #[serde(rename = "log_setting", default)]
    pub log_setting: Patch<String>,
    #[serde(rename = "log_start", default)]
    pub log_start: Patch<bool>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "negate_destination", default)]
    pub negate_destination: Optional<bool>,
    #[serde(rename = "negate_source", default)]
    pub negate_source: Optional<bool>,
    #[serde(rename = "profile_setting", default)]
    pub profile_setting: Patch<SecurityRuleProfileSetting>,
    #[serde(rename = "rulebase", default)]
    pub rulebase: Patch<SecurityRuleRulebase>,
    #[serde(rename = "schedule", default)]
    pub schedule: Patch<String>,
    #[serde(rename = "service", default)]
    pub service: Optional<Vec<String>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "source", default)]
    pub source: Optional<Vec<String>>,
    #[serde(rename = "source_hip", default)]
    pub source_hip: Optional<Vec<String>>,
    #[serde(rename = "source_user", default)]
    pub source_user: Optional<Vec<String>>,
    #[serde(rename = "tag", default)]
    pub tag: Optional<Vec<String>>,
    #[serde(rename = "to", default)]
    pub to: Optional<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SecurityRuleCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "action",
            "application",
            "category",
            "description",
            "destination",
            "destination_hip",
            "device",
            "disabled",
            "folder",
            "from",
            "log_end",
            "log_setting",
            "log_start",
            "name",
            "negate_destination",
            "negate_source",
            "profile_setting",
            "rulebase",
            "schedule",
            "service",
            "snippet",
            "source",
            "source_hip",
            "source_user",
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
        if !self.action.is_unset() {
            map.serialize_entry("action", &self.action)?;
        }
        if !self.application.is_unset() {
            map.serialize_entry("application", &self.application)?;
        }
        if !self.category.is_unset() {
            map.serialize_entry("category", &self.category)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.destination.is_unset() {
            map.serialize_entry("destination", &self.destination)?;
        }
        if !self.destination_hip.is_unset() {
            map.serialize_entry("destination_hip", &self.destination_hip)?;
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
        if !self.log_end.is_unset() {
            map.serialize_entry("log_end", &self.log_end)?;
        }
        if !self.log_setting.is_unset() {
            map.serialize_entry("log_setting", &self.log_setting)?;
        }
        if !self.log_start.is_unset() {
            map.serialize_entry("log_start", &self.log_start)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.negate_destination.is_unset() {
            map.serialize_entry("negate_destination", &self.negate_destination)?;
        }
        if !self.negate_source.is_unset() {
            map.serialize_entry("negate_source", &self.negate_source)?;
        }
        if !self.profile_setting.is_unset() {
            map.serialize_entry("profile_setting", &self.profile_setting)?;
        }
        if !self.rulebase.is_unset() {
            map.serialize_entry("rulebase", &self.rulebase)?;
        }
        if !self.schedule.is_unset() {
            map.serialize_entry("schedule", &self.schedule)?;
        }
        if !self.service.is_unset() {
            map.serialize_entry("service", &self.service)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.source.is_unset() {
            map.serialize_entry("source", &self.source)?;
        }
        if !self.source_hip.is_unset() {
            map.serialize_entry("source_hip", &self.source_hip)?;
        }
        if !self.source_user.is_unset() {
            map.serialize_entry("source_user", &self.source_user)?;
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
impl SecurityRuleCreateModel {
    pub fn builder() -> SecurityRuleCreateModelBuilder {
        <SecurityRuleCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct SecurityRuleCreateModelBuilder {
    action: Optional<SecurityRuleAction>,
    application: Optional<Vec<String>>,
    category: Optional<Vec<String>>,
    description: Patch<String>,
    destination: Optional<Vec<String>>,
    destination_hip: Optional<Vec<String>>,
    device: Patch<String>,
    disabled: Optional<bool>,
    folder: Patch<String>,
    from: Optional<Vec<String>>,
    log_end: Patch<bool>,
    log_setting: Patch<String>,
    log_start: Patch<bool>,
    name: Option<String>,
    negate_destination: Optional<bool>,
    negate_source: Optional<bool>,
    profile_setting: Patch<SecurityRuleProfileSetting>,
    rulebase: Patch<SecurityRuleRulebase>,
    schedule: Patch<String>,
    service: Optional<Vec<String>>,
    snippet: Patch<String>,
    source: Optional<Vec<String>>,
    source_hip: Optional<Vec<String>>,
    source_user: Optional<Vec<String>>,
    tag: Optional<Vec<String>>,
    to: Optional<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl SecurityRuleCreateModelBuilder {
    pub fn action(mut self, value: Optional<SecurityRuleAction>) -> Self {
        self.action = value;
        self
    }
    pub fn application(mut self, value: Optional<Vec<String>>) -> Self {
        self.application = value;
        self
    }
    pub fn category(mut self, value: Optional<Vec<String>>) -> Self {
        self.category = value;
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
    pub fn destination_hip(mut self, value: Optional<Vec<String>>) -> Self {
        self.destination_hip = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn disabled(mut self, value: Optional<bool>) -> Self {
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
    pub fn log_end(mut self, value: Patch<bool>) -> Self {
        self.log_end = value;
        self
    }
    pub fn log_setting(mut self, value: Patch<String>) -> Self {
        self.log_setting = value;
        self
    }
    pub fn log_start(mut self, value: Patch<bool>) -> Self {
        self.log_start = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn negate_destination(mut self, value: Optional<bool>) -> Self {
        self.negate_destination = value;
        self
    }
    pub fn negate_source(mut self, value: Optional<bool>) -> Self {
        self.negate_source = value;
        self
    }
    pub fn profile_setting(mut self, value: Patch<SecurityRuleProfileSetting>) -> Self {
        self.profile_setting = value;
        self
    }
    pub fn rulebase(mut self, value: Patch<SecurityRuleRulebase>) -> Self {
        self.rulebase = value;
        self
    }
    pub fn schedule(mut self, value: Patch<String>) -> Self {
        self.schedule = value;
        self
    }
    pub fn service(mut self, value: Optional<Vec<String>>) -> Self {
        self.service = value;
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
    pub fn source_hip(mut self, value: Optional<Vec<String>>) -> Self {
        self.source_hip = value;
        self
    }
    pub fn source_user(mut self, value: Optional<Vec<String>>) -> Self {
        self.source_user = value;
        self
    }
    pub fn tag(mut self, value: Optional<Vec<String>>) -> Self {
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
    pub fn build(self) -> crate::Result<SecurityRuleCreateModel> {
        Ok(SecurityRuleCreateModel {
            action: self.action,
            application: self.application,
            category: self.category,
            description: self.description,
            destination: self.destination,
            destination_hip: self.destination_hip,
            device: self.device,
            disabled: self.disabled,
            folder: self.folder,
            from: self.from,
            log_end: self.log_end,
            log_setting: self.log_setting,
            log_start: self.log_start,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            negate_destination: self.negate_destination,
            negate_source: self.negate_source,
            profile_setting: self.profile_setting,
            rulebase: self.rulebase,
            schedule: self.schedule,
            service: self.service,
            snippet: self.snippet,
            source: self.source,
            source_hip: self.source_hip,
            source_user: self.source_user,
            tag: self.tag,
            to: self.to,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for SecurityRuleCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecurityRuleCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for SecurityRuleCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecurityRuleCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.security_rules.SecurityRuleMoveModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SecurityRuleMoveModel {
    #[serde(rename = "destination")]
    pub destination: SecurityRuleMoveDestination,
    #[serde(rename = "destination_rule", default)]
    pub destination_rule: Patch<String>,
    #[serde(rename = "rulebase")]
    pub rulebase: SecurityRuleRulebase,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SecurityRuleMoveModel {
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
impl SecurityRuleMoveModel {
    pub fn builder() -> SecurityRuleMoveModelBuilder {
        <SecurityRuleMoveModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct SecurityRuleMoveModelBuilder {
    destination: Option<SecurityRuleMoveDestination>,
    destination_rule: Patch<String>,
    rulebase: Option<SecurityRuleRulebase>,
    extensions: Extensions<JsonValue>,
}
impl SecurityRuleMoveModelBuilder {
    pub fn destination(mut self, value: SecurityRuleMoveDestination) -> Self {
        self.destination = Some(value);
        self
    }
    pub fn destination_rule(mut self, value: Patch<String>) -> Self {
        self.destination_rule = value;
        self
    }
    pub fn rulebase(mut self, value: SecurityRuleRulebase) -> Self {
        self.rulebase = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SecurityRuleMoveModel> {
        Ok(SecurityRuleMoveModel {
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
impl fmt::Debug for SecurityRuleMoveModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecurityRuleMoveModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for SecurityRuleMoveModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecurityRuleMoveModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.security_rules.SecurityRuleProfileSetting`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SecurityRuleProfileSetting {
    #[serde(rename = "group", default)]
    pub group: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SecurityRuleProfileSetting {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["group"];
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
        if !self.group.is_unset() {
            map.serialize_entry("group", &self.group)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SecurityRuleProfileSetting {
    pub fn builder() -> SecurityRuleProfileSettingBuilder {
        <SecurityRuleProfileSettingBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct SecurityRuleProfileSettingBuilder {
    group: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl SecurityRuleProfileSettingBuilder {
    pub fn group(mut self, value: Patch<Vec<String>>) -> Self {
        self.group = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SecurityRuleProfileSetting> {
        Ok(SecurityRuleProfileSetting {
            group: self.group,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for SecurityRuleProfileSettingBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecurityRuleProfileSettingBuilder([REDACTED])")
    }
}
impl fmt::Debug for SecurityRuleProfileSetting {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecurityRuleProfileSetting([REDACTED])")
    }
}

/// Native typed union derived from pan-scm-sdk 0.15.1 (`scm.models.security.security_rules.SecurityRuleResponseModel.device`).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum SecurityRuleResponseModelDevice {
    Map(TypedMap<JsonValue>),
    String(String),
    Unknown(JsonValue),
}
impl fmt::Debug for SecurityRuleResponseModelDevice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecurityRuleResponseModelDevice([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.security_rules.SecurityRuleResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SecurityRuleResponseModel {
    #[serde(rename = "action", default)]
    pub action: Optional<SecurityRuleAction>,
    #[serde(rename = "application", default)]
    pub application: Optional<Vec<String>>,
    #[serde(rename = "category", default)]
    pub category: Optional<Vec<String>>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "destination", default)]
    pub destination: Optional<Vec<String>>,
    #[serde(rename = "destination_hip", default)]
    pub destination_hip: Optional<Vec<String>>,
    #[serde(rename = "device", default)]
    pub device: Patch<SecurityRuleResponseModelDevice>,
    #[serde(rename = "disabled", default)]
    pub disabled: Optional<bool>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "from", default)]
    pub from: Optional<Vec<String>>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "log_end", default)]
    pub log_end: Patch<bool>,
    #[serde(rename = "log_setting", default)]
    pub log_setting: Patch<String>,
    #[serde(rename = "log_start", default)]
    pub log_start: Patch<bool>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "negate_destination", default)]
    pub negate_destination: Optional<bool>,
    #[serde(rename = "negate_source", default)]
    pub negate_source: Optional<bool>,
    #[serde(rename = "policy_type", default)]
    pub policy_type: Patch<String>,
    #[serde(rename = "profile_setting", default)]
    pub profile_setting: Patch<SecurityRuleProfileSetting>,
    #[serde(rename = "rulebase", default)]
    pub rulebase: Patch<SecurityRuleRulebase>,
    #[serde(rename = "schedule", default)]
    pub schedule: Patch<String>,
    #[serde(rename = "service", default)]
    pub service: Optional<Vec<String>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "source", default)]
    pub source: Optional<Vec<String>>,
    #[serde(rename = "source_hip", default)]
    pub source_hip: Optional<Vec<String>>,
    #[serde(rename = "source_user", default)]
    pub source_user: Optional<Vec<String>>,
    #[serde(rename = "tag", default)]
    pub tag: Optional<Vec<String>>,
    #[serde(rename = "to", default)]
    pub to: Optional<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SecurityRuleResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "action",
            "application",
            "category",
            "description",
            "destination",
            "destination_hip",
            "device",
            "disabled",
            "folder",
            "from",
            "id",
            "log_end",
            "log_setting",
            "log_start",
            "name",
            "negate_destination",
            "negate_source",
            "policy_type",
            "profile_setting",
            "rulebase",
            "schedule",
            "service",
            "snippet",
            "source",
            "source_hip",
            "source_user",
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
        if !self.action.is_unset() {
            map.serialize_entry("action", &self.action)?;
        }
        if !self.application.is_unset() {
            map.serialize_entry("application", &self.application)?;
        }
        if !self.category.is_unset() {
            map.serialize_entry("category", &self.category)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.destination.is_unset() {
            map.serialize_entry("destination", &self.destination)?;
        }
        if !self.destination_hip.is_unset() {
            map.serialize_entry("destination_hip", &self.destination_hip)?;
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
        map.serialize_entry("id", &self.id)?;
        if !self.log_end.is_unset() {
            map.serialize_entry("log_end", &self.log_end)?;
        }
        if !self.log_setting.is_unset() {
            map.serialize_entry("log_setting", &self.log_setting)?;
        }
        if !self.log_start.is_unset() {
            map.serialize_entry("log_start", &self.log_start)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.negate_destination.is_unset() {
            map.serialize_entry("negate_destination", &self.negate_destination)?;
        }
        if !self.negate_source.is_unset() {
            map.serialize_entry("negate_source", &self.negate_source)?;
        }
        if !self.policy_type.is_unset() {
            map.serialize_entry("policy_type", &self.policy_type)?;
        }
        if !self.profile_setting.is_unset() {
            map.serialize_entry("profile_setting", &self.profile_setting)?;
        }
        if !self.rulebase.is_unset() {
            map.serialize_entry("rulebase", &self.rulebase)?;
        }
        if !self.schedule.is_unset() {
            map.serialize_entry("schedule", &self.schedule)?;
        }
        if !self.service.is_unset() {
            map.serialize_entry("service", &self.service)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.source.is_unset() {
            map.serialize_entry("source", &self.source)?;
        }
        if !self.source_hip.is_unset() {
            map.serialize_entry("source_hip", &self.source_hip)?;
        }
        if !self.source_user.is_unset() {
            map.serialize_entry("source_user", &self.source_user)?;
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
impl SecurityRuleResponseModel {
    pub fn builder() -> SecurityRuleResponseModelBuilder {
        <SecurityRuleResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct SecurityRuleResponseModelBuilder {
    action: Optional<SecurityRuleAction>,
    application: Optional<Vec<String>>,
    category: Optional<Vec<String>>,
    description: Patch<String>,
    destination: Optional<Vec<String>>,
    destination_hip: Optional<Vec<String>>,
    device: Patch<SecurityRuleResponseModelDevice>,
    disabled: Optional<bool>,
    folder: Patch<String>,
    from: Optional<Vec<String>>,
    id: Option<String>,
    log_end: Patch<bool>,
    log_setting: Patch<String>,
    log_start: Patch<bool>,
    name: Option<String>,
    negate_destination: Optional<bool>,
    negate_source: Optional<bool>,
    policy_type: Patch<String>,
    profile_setting: Patch<SecurityRuleProfileSetting>,
    rulebase: Patch<SecurityRuleRulebase>,
    schedule: Patch<String>,
    service: Optional<Vec<String>>,
    snippet: Patch<String>,
    source: Optional<Vec<String>>,
    source_hip: Optional<Vec<String>>,
    source_user: Optional<Vec<String>>,
    tag: Optional<Vec<String>>,
    to: Optional<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl SecurityRuleResponseModelBuilder {
    pub fn action(mut self, value: Optional<SecurityRuleAction>) -> Self {
        self.action = value;
        self
    }
    pub fn application(mut self, value: Optional<Vec<String>>) -> Self {
        self.application = value;
        self
    }
    pub fn category(mut self, value: Optional<Vec<String>>) -> Self {
        self.category = value;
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
    pub fn destination_hip(mut self, value: Optional<Vec<String>>) -> Self {
        self.destination_hip = value;
        self
    }
    pub fn device(mut self, value: Patch<SecurityRuleResponseModelDevice>) -> Self {
        self.device = value;
        self
    }
    pub fn disabled(mut self, value: Optional<bool>) -> Self {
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
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn log_end(mut self, value: Patch<bool>) -> Self {
        self.log_end = value;
        self
    }
    pub fn log_setting(mut self, value: Patch<String>) -> Self {
        self.log_setting = value;
        self
    }
    pub fn log_start(mut self, value: Patch<bool>) -> Self {
        self.log_start = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn negate_destination(mut self, value: Optional<bool>) -> Self {
        self.negate_destination = value;
        self
    }
    pub fn negate_source(mut self, value: Optional<bool>) -> Self {
        self.negate_source = value;
        self
    }
    pub fn policy_type(mut self, value: Patch<String>) -> Self {
        self.policy_type = value;
        self
    }
    pub fn profile_setting(mut self, value: Patch<SecurityRuleProfileSetting>) -> Self {
        self.profile_setting = value;
        self
    }
    pub fn rulebase(mut self, value: Patch<SecurityRuleRulebase>) -> Self {
        self.rulebase = value;
        self
    }
    pub fn schedule(mut self, value: Patch<String>) -> Self {
        self.schedule = value;
        self
    }
    pub fn service(mut self, value: Optional<Vec<String>>) -> Self {
        self.service = value;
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
    pub fn source_hip(mut self, value: Optional<Vec<String>>) -> Self {
        self.source_hip = value;
        self
    }
    pub fn source_user(mut self, value: Optional<Vec<String>>) -> Self {
        self.source_user = value;
        self
    }
    pub fn tag(mut self, value: Optional<Vec<String>>) -> Self {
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
    pub fn build(self) -> crate::Result<SecurityRuleResponseModel> {
        Ok(SecurityRuleResponseModel {
            action: self.action,
            application: self.application,
            category: self.category,
            description: self.description,
            destination: self.destination,
            destination_hip: self.destination_hip,
            device: self.device,
            disabled: self.disabled,
            folder: self.folder,
            from: self.from,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            log_end: self.log_end,
            log_setting: self.log_setting,
            log_start: self.log_start,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            negate_destination: self.negate_destination,
            negate_source: self.negate_source,
            policy_type: self.policy_type,
            profile_setting: self.profile_setting,
            rulebase: self.rulebase,
            schedule: self.schedule,
            service: self.service,
            snippet: self.snippet,
            source: self.source,
            source_hip: self.source_hip,
            source_user: self.source_user,
            tag: self.tag,
            to: self.to,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for SecurityRuleResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecurityRuleResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for SecurityRuleResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecurityRuleResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.security_rules.SecurityRuleUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SecurityRuleUpdateModel {
    #[serde(rename = "action", default)]
    pub action: Optional<SecurityRuleAction>,
    #[serde(rename = "application", default)]
    pub application: Optional<Vec<String>>,
    #[serde(rename = "category", default)]
    pub category: Optional<Vec<String>>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "destination", default)]
    pub destination: Optional<Vec<String>>,
    #[serde(rename = "destination_hip", default)]
    pub destination_hip: Optional<Vec<String>>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "disabled", default)]
    pub disabled: Optional<bool>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "from", default)]
    pub from: Optional<Vec<String>>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "log_end", default)]
    pub log_end: Patch<bool>,
    #[serde(rename = "log_setting", default)]
    pub log_setting: Patch<String>,
    #[serde(rename = "log_start", default)]
    pub log_start: Patch<bool>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "negate_destination", default)]
    pub negate_destination: Optional<bool>,
    #[serde(rename = "negate_source", default)]
    pub negate_source: Optional<bool>,
    #[serde(rename = "profile_setting", default)]
    pub profile_setting: Patch<SecurityRuleProfileSetting>,
    #[serde(rename = "rulebase", default)]
    pub rulebase: Patch<SecurityRuleRulebase>,
    #[serde(rename = "schedule", default)]
    pub schedule: Patch<String>,
    #[serde(rename = "service", default)]
    pub service: Optional<Vec<String>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "source", default)]
    pub source: Optional<Vec<String>>,
    #[serde(rename = "source_hip", default)]
    pub source_hip: Optional<Vec<String>>,
    #[serde(rename = "source_user", default)]
    pub source_user: Optional<Vec<String>>,
    #[serde(rename = "tag", default)]
    pub tag: Optional<Vec<String>>,
    #[serde(rename = "to", default)]
    pub to: Optional<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SecurityRuleUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "action",
            "application",
            "category",
            "description",
            "destination",
            "destination_hip",
            "device",
            "disabled",
            "folder",
            "from",
            "id",
            "log_end",
            "log_setting",
            "log_start",
            "name",
            "negate_destination",
            "negate_source",
            "profile_setting",
            "rulebase",
            "schedule",
            "service",
            "snippet",
            "source",
            "source_hip",
            "source_user",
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
        if !self.action.is_unset() {
            map.serialize_entry("action", &self.action)?;
        }
        if !self.application.is_unset() {
            map.serialize_entry("application", &self.application)?;
        }
        if !self.category.is_unset() {
            map.serialize_entry("category", &self.category)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.destination.is_unset() {
            map.serialize_entry("destination", &self.destination)?;
        }
        if !self.destination_hip.is_unset() {
            map.serialize_entry("destination_hip", &self.destination_hip)?;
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
        map.serialize_entry("id", &self.id)?;
        if !self.log_end.is_unset() {
            map.serialize_entry("log_end", &self.log_end)?;
        }
        if !self.log_setting.is_unset() {
            map.serialize_entry("log_setting", &self.log_setting)?;
        }
        if !self.log_start.is_unset() {
            map.serialize_entry("log_start", &self.log_start)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.negate_destination.is_unset() {
            map.serialize_entry("negate_destination", &self.negate_destination)?;
        }
        if !self.negate_source.is_unset() {
            map.serialize_entry("negate_source", &self.negate_source)?;
        }
        if !self.profile_setting.is_unset() {
            map.serialize_entry("profile_setting", &self.profile_setting)?;
        }
        if !self.rulebase.is_unset() {
            map.serialize_entry("rulebase", &self.rulebase)?;
        }
        if !self.schedule.is_unset() {
            map.serialize_entry("schedule", &self.schedule)?;
        }
        if !self.service.is_unset() {
            map.serialize_entry("service", &self.service)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.source.is_unset() {
            map.serialize_entry("source", &self.source)?;
        }
        if !self.source_hip.is_unset() {
            map.serialize_entry("source_hip", &self.source_hip)?;
        }
        if !self.source_user.is_unset() {
            map.serialize_entry("source_user", &self.source_user)?;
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
impl SecurityRuleUpdateModel {
    pub fn builder() -> SecurityRuleUpdateModelBuilder {
        <SecurityRuleUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct SecurityRuleUpdateModelBuilder {
    action: Optional<SecurityRuleAction>,
    application: Optional<Vec<String>>,
    category: Optional<Vec<String>>,
    description: Patch<String>,
    destination: Optional<Vec<String>>,
    destination_hip: Optional<Vec<String>>,
    device: Patch<String>,
    disabled: Optional<bool>,
    folder: Patch<String>,
    from: Optional<Vec<String>>,
    id: Option<String>,
    log_end: Patch<bool>,
    log_setting: Patch<String>,
    log_start: Patch<bool>,
    name: Option<String>,
    negate_destination: Optional<bool>,
    negate_source: Optional<bool>,
    profile_setting: Patch<SecurityRuleProfileSetting>,
    rulebase: Patch<SecurityRuleRulebase>,
    schedule: Patch<String>,
    service: Optional<Vec<String>>,
    snippet: Patch<String>,
    source: Optional<Vec<String>>,
    source_hip: Optional<Vec<String>>,
    source_user: Optional<Vec<String>>,
    tag: Optional<Vec<String>>,
    to: Optional<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl SecurityRuleUpdateModelBuilder {
    pub fn action(mut self, value: Optional<SecurityRuleAction>) -> Self {
        self.action = value;
        self
    }
    pub fn application(mut self, value: Optional<Vec<String>>) -> Self {
        self.application = value;
        self
    }
    pub fn category(mut self, value: Optional<Vec<String>>) -> Self {
        self.category = value;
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
    pub fn destination_hip(mut self, value: Optional<Vec<String>>) -> Self {
        self.destination_hip = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn disabled(mut self, value: Optional<bool>) -> Self {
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
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn log_end(mut self, value: Patch<bool>) -> Self {
        self.log_end = value;
        self
    }
    pub fn log_setting(mut self, value: Patch<String>) -> Self {
        self.log_setting = value;
        self
    }
    pub fn log_start(mut self, value: Patch<bool>) -> Self {
        self.log_start = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn negate_destination(mut self, value: Optional<bool>) -> Self {
        self.negate_destination = value;
        self
    }
    pub fn negate_source(mut self, value: Optional<bool>) -> Self {
        self.negate_source = value;
        self
    }
    pub fn profile_setting(mut self, value: Patch<SecurityRuleProfileSetting>) -> Self {
        self.profile_setting = value;
        self
    }
    pub fn rulebase(mut self, value: Patch<SecurityRuleRulebase>) -> Self {
        self.rulebase = value;
        self
    }
    pub fn schedule(mut self, value: Patch<String>) -> Self {
        self.schedule = value;
        self
    }
    pub fn service(mut self, value: Optional<Vec<String>>) -> Self {
        self.service = value;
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
    pub fn source_hip(mut self, value: Optional<Vec<String>>) -> Self {
        self.source_hip = value;
        self
    }
    pub fn source_user(mut self, value: Optional<Vec<String>>) -> Self {
        self.source_user = value;
        self
    }
    pub fn tag(mut self, value: Optional<Vec<String>>) -> Self {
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
    pub fn build(self) -> crate::Result<SecurityRuleUpdateModel> {
        Ok(SecurityRuleUpdateModel {
            action: self.action,
            application: self.application,
            category: self.category,
            description: self.description,
            destination: self.destination,
            destination_hip: self.destination_hip,
            device: self.device,
            disabled: self.disabled,
            folder: self.folder,
            from: self.from,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            log_end: self.log_end,
            log_setting: self.log_setting,
            log_start: self.log_start,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            negate_destination: self.negate_destination,
            negate_source: self.negate_source,
            profile_setting: self.profile_setting,
            rulebase: self.rulebase,
            schedule: self.schedule,
            service: self.service,
            snippet: self.snippet,
            source: self.source,
            source_hip: self.source_hip,
            source_user: self.source_user,
            tag: self.tag,
            to: self.to,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for SecurityRuleUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecurityRuleUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for SecurityRuleUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecurityRuleUpdateModel([REDACTED])")
    }
}
