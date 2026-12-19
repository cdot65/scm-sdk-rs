//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.security.decryption_rules`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.security.decryption_rules.DecryptionRuleAction`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DecryptionRuleAction {
    Decrypt,
    NoDecrypt,
    Unknown(String),
}
impl DecryptionRuleAction {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Decrypt => "decrypt",
            Self::NoDecrypt => "no-decrypt",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for DecryptionRuleAction {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DecryptionRuleAction {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "decrypt" => Self::Decrypt,
            "no-decrypt" => Self::NoDecrypt,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for DecryptionRuleAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DecryptionRuleAction([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.security.decryption_rules.DecryptionRuleMoveDestination`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DecryptionRuleMoveDestination {
    Top,
    Bottom,
    Before,
    After,
    Unknown(String),
}
impl DecryptionRuleMoveDestination {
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
impl Serialize for DecryptionRuleMoveDestination {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DecryptionRuleMoveDestination {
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
impl fmt::Debug for DecryptionRuleMoveDestination {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DecryptionRuleMoveDestination([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.security.decryption_rules.DecryptionRuleRulebase`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DecryptionRuleRulebase {
    Pre,
    Post,
    Unknown(String),
}
impl DecryptionRuleRulebase {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Pre => "pre",
            Self::Post => "post",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for DecryptionRuleRulebase {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DecryptionRuleRulebase {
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
impl fmt::Debug for DecryptionRuleRulebase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DecryptionRuleRulebase([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.decryption_rules.DecryptionRuleBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DecryptionRuleBaseModel {
    #[serde(rename = "action", default)]
    pub action: Patch<DecryptionRuleAction>,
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
    #[serde(rename = "log_fail", default)]
    pub log_fail: Patch<bool>,
    #[serde(rename = "log_setting", default)]
    pub log_setting: Patch<String>,
    #[serde(rename = "log_success", default)]
    pub log_success: Patch<bool>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "negate_destination", default)]
    pub negate_destination: Optional<bool>,
    #[serde(rename = "negate_source", default)]
    pub negate_source: Optional<bool>,
    #[serde(rename = "profile", default)]
    pub profile: Patch<String>,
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
    #[serde(rename = "type", default)]
    pub r#type: Patch<DecryptionRuleType>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DecryptionRuleBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "action",
            "category",
            "description",
            "destination",
            "destination_hip",
            "device",
            "disabled",
            "folder",
            "from",
            "log_fail",
            "log_setting",
            "log_success",
            "name",
            "negate_destination",
            "negate_source",
            "profile",
            "service",
            "snippet",
            "source",
            "source_hip",
            "source_user",
            "tag",
            "to",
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
        if !self.action.is_unset() {
            map.serialize_entry("action", &self.action)?;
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
        if !self.log_fail.is_unset() {
            map.serialize_entry("log_fail", &self.log_fail)?;
        }
        if !self.log_setting.is_unset() {
            map.serialize_entry("log_setting", &self.log_setting)?;
        }
        if !self.log_success.is_unset() {
            map.serialize_entry("log_success", &self.log_success)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.negate_destination.is_unset() {
            map.serialize_entry("negate_destination", &self.negate_destination)?;
        }
        if !self.negate_source.is_unset() {
            map.serialize_entry("negate_source", &self.negate_source)?;
        }
        if !self.profile.is_unset() {
            map.serialize_entry("profile", &self.profile)?;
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
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DecryptionRuleBaseModel {
    pub fn builder() -> DecryptionRuleBaseModelBuilder {
        <DecryptionRuleBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DecryptionRuleBaseModelBuilder {
    action: Patch<DecryptionRuleAction>,
    category: Optional<Vec<String>>,
    description: Patch<String>,
    destination: Optional<Vec<String>>,
    destination_hip: Optional<Vec<String>>,
    device: Patch<String>,
    disabled: Optional<bool>,
    folder: Patch<String>,
    from: Optional<Vec<String>>,
    log_fail: Patch<bool>,
    log_setting: Patch<String>,
    log_success: Patch<bool>,
    name: Option<String>,
    negate_destination: Optional<bool>,
    negate_source: Optional<bool>,
    profile: Patch<String>,
    service: Optional<Vec<String>>,
    snippet: Patch<String>,
    source: Optional<Vec<String>>,
    source_hip: Optional<Vec<String>>,
    source_user: Optional<Vec<String>>,
    tag: Optional<Vec<String>>,
    to: Optional<Vec<String>>,
    r#type: Patch<DecryptionRuleType>,
    extensions: Extensions<JsonValue>,
}
impl DecryptionRuleBaseModelBuilder {
    pub fn action(mut self, value: Patch<DecryptionRuleAction>) -> Self {
        self.action = value;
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
    pub fn log_fail(mut self, value: Patch<bool>) -> Self {
        self.log_fail = value;
        self
    }
    pub fn log_setting(mut self, value: Patch<String>) -> Self {
        self.log_setting = value;
        self
    }
    pub fn log_success(mut self, value: Patch<bool>) -> Self {
        self.log_success = value;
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
    pub fn profile(mut self, value: Patch<String>) -> Self {
        self.profile = value;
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
    pub fn r#type(mut self, value: Patch<DecryptionRuleType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DecryptionRuleBaseModel> {
        Ok(DecryptionRuleBaseModel {
            action: self.action,
            category: self.category,
            description: self.description,
            destination: self.destination,
            destination_hip: self.destination_hip,
            device: self.device,
            disabled: self.disabled,
            folder: self.folder,
            from: self.from,
            log_fail: self.log_fail,
            log_setting: self.log_setting,
            log_success: self.log_success,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            negate_destination: self.negate_destination,
            negate_source: self.negate_source,
            profile: self.profile,
            service: self.service,
            snippet: self.snippet,
            source: self.source,
            source_hip: self.source_hip,
            source_user: self.source_user,
            tag: self.tag,
            to: self.to,
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DecryptionRuleBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DecryptionRuleBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for DecryptionRuleBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DecryptionRuleBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.decryption_rules.DecryptionRuleCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DecryptionRuleCreateModel {
    #[serde(rename = "action", default)]
    pub action: Patch<DecryptionRuleAction>,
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
    #[serde(rename = "log_fail", default)]
    pub log_fail: Patch<bool>,
    #[serde(rename = "log_setting", default)]
    pub log_setting: Patch<String>,
    #[serde(rename = "log_success", default)]
    pub log_success: Patch<bool>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "negate_destination", default)]
    pub negate_destination: Optional<bool>,
    #[serde(rename = "negate_source", default)]
    pub negate_source: Optional<bool>,
    #[serde(rename = "profile", default)]
    pub profile: Patch<String>,
    #[serde(rename = "rulebase", default)]
    pub rulebase: Patch<DecryptionRuleRulebase>,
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
    #[serde(rename = "type", default)]
    pub r#type: Patch<DecryptionRuleType>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DecryptionRuleCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "action",
            "category",
            "description",
            "destination",
            "destination_hip",
            "device",
            "disabled",
            "folder",
            "from",
            "log_fail",
            "log_setting",
            "log_success",
            "name",
            "negate_destination",
            "negate_source",
            "profile",
            "rulebase",
            "service",
            "snippet",
            "source",
            "source_hip",
            "source_user",
            "tag",
            "to",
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
        if !self.action.is_unset() {
            map.serialize_entry("action", &self.action)?;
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
        if !self.log_fail.is_unset() {
            map.serialize_entry("log_fail", &self.log_fail)?;
        }
        if !self.log_setting.is_unset() {
            map.serialize_entry("log_setting", &self.log_setting)?;
        }
        if !self.log_success.is_unset() {
            map.serialize_entry("log_success", &self.log_success)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.negate_destination.is_unset() {
            map.serialize_entry("negate_destination", &self.negate_destination)?;
        }
        if !self.negate_source.is_unset() {
            map.serialize_entry("negate_source", &self.negate_source)?;
        }
        if !self.profile.is_unset() {
            map.serialize_entry("profile", &self.profile)?;
        }
        if !self.rulebase.is_unset() {
            map.serialize_entry("rulebase", &self.rulebase)?;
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
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DecryptionRuleCreateModel {
    pub fn builder() -> DecryptionRuleCreateModelBuilder {
        <DecryptionRuleCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DecryptionRuleCreateModelBuilder {
    action: Patch<DecryptionRuleAction>,
    category: Optional<Vec<String>>,
    description: Patch<String>,
    destination: Optional<Vec<String>>,
    destination_hip: Optional<Vec<String>>,
    device: Patch<String>,
    disabled: Optional<bool>,
    folder: Patch<String>,
    from: Optional<Vec<String>>,
    log_fail: Patch<bool>,
    log_setting: Patch<String>,
    log_success: Patch<bool>,
    name: Option<String>,
    negate_destination: Optional<bool>,
    negate_source: Optional<bool>,
    profile: Patch<String>,
    rulebase: Patch<DecryptionRuleRulebase>,
    service: Optional<Vec<String>>,
    snippet: Patch<String>,
    source: Optional<Vec<String>>,
    source_hip: Optional<Vec<String>>,
    source_user: Optional<Vec<String>>,
    tag: Optional<Vec<String>>,
    to: Optional<Vec<String>>,
    r#type: Patch<DecryptionRuleType>,
    extensions: Extensions<JsonValue>,
}
impl DecryptionRuleCreateModelBuilder {
    pub fn action(mut self, value: Patch<DecryptionRuleAction>) -> Self {
        self.action = value;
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
    pub fn log_fail(mut self, value: Patch<bool>) -> Self {
        self.log_fail = value;
        self
    }
    pub fn log_setting(mut self, value: Patch<String>) -> Self {
        self.log_setting = value;
        self
    }
    pub fn log_success(mut self, value: Patch<bool>) -> Self {
        self.log_success = value;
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
    pub fn profile(mut self, value: Patch<String>) -> Self {
        self.profile = value;
        self
    }
    pub fn rulebase(mut self, value: Patch<DecryptionRuleRulebase>) -> Self {
        self.rulebase = value;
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
    pub fn r#type(mut self, value: Patch<DecryptionRuleType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DecryptionRuleCreateModel> {
        Ok(DecryptionRuleCreateModel {
            action: self.action,
            category: self.category,
            description: self.description,
            destination: self.destination,
            destination_hip: self.destination_hip,
            device: self.device,
            disabled: self.disabled,
            folder: self.folder,
            from: self.from,
            log_fail: self.log_fail,
            log_setting: self.log_setting,
            log_success: self.log_success,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            negate_destination: self.negate_destination,
            negate_source: self.negate_source,
            profile: self.profile,
            rulebase: self.rulebase,
            service: self.service,
            snippet: self.snippet,
            source: self.source,
            source_hip: self.source_hip,
            source_user: self.source_user,
            tag: self.tag,
            to: self.to,
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DecryptionRuleCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DecryptionRuleCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for DecryptionRuleCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DecryptionRuleCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.decryption_rules.DecryptionRuleMoveModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DecryptionRuleMoveModel {
    #[serde(rename = "destination")]
    pub destination: DecryptionRuleMoveDestination,
    #[serde(rename = "destination_rule", default)]
    pub destination_rule: Patch<String>,
    #[serde(rename = "rulebase")]
    pub rulebase: DecryptionRuleRulebase,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DecryptionRuleMoveModel {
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
impl DecryptionRuleMoveModel {
    pub fn builder() -> DecryptionRuleMoveModelBuilder {
        <DecryptionRuleMoveModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DecryptionRuleMoveModelBuilder {
    destination: Option<DecryptionRuleMoveDestination>,
    destination_rule: Patch<String>,
    rulebase: Option<DecryptionRuleRulebase>,
    extensions: Extensions<JsonValue>,
}
impl DecryptionRuleMoveModelBuilder {
    pub fn destination(mut self, value: DecryptionRuleMoveDestination) -> Self {
        self.destination = Some(value);
        self
    }
    pub fn destination_rule(mut self, value: Patch<String>) -> Self {
        self.destination_rule = value;
        self
    }
    pub fn rulebase(mut self, value: DecryptionRuleRulebase) -> Self {
        self.rulebase = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DecryptionRuleMoveModel> {
        Ok(DecryptionRuleMoveModel {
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
impl fmt::Debug for DecryptionRuleMoveModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DecryptionRuleMoveModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for DecryptionRuleMoveModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DecryptionRuleMoveModel([REDACTED])")
    }
}

/// Native typed union derived from pan-scm-sdk 0.15.1 (`scm.models.security.decryption_rules.DecryptionRuleResponseModel.device`).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum DecryptionRuleResponseModelDevice {
    Map(TypedMap<JsonValue>),
    String(String),
    Unknown(JsonValue),
}
impl fmt::Debug for DecryptionRuleResponseModelDevice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DecryptionRuleResponseModelDevice([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.decryption_rules.DecryptionRuleResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DecryptionRuleResponseModel {
    #[serde(rename = "action", default)]
    pub action: Patch<DecryptionRuleAction>,
    #[serde(rename = "category", default)]
    pub category: Optional<Vec<String>>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "destination", default)]
    pub destination: Optional<Vec<String>>,
    #[serde(rename = "destination_hip", default)]
    pub destination_hip: Optional<Vec<String>>,
    #[serde(rename = "device", default)]
    pub device: Patch<DecryptionRuleResponseModelDevice>,
    #[serde(rename = "disabled", default)]
    pub disabled: Optional<bool>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "from", default)]
    pub from: Optional<Vec<String>>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "log_fail", default)]
    pub log_fail: Patch<bool>,
    #[serde(rename = "log_setting", default)]
    pub log_setting: Patch<String>,
    #[serde(rename = "log_success", default)]
    pub log_success: Patch<bool>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "negate_destination", default)]
    pub negate_destination: Optional<bool>,
    #[serde(rename = "negate_source", default)]
    pub negate_source: Optional<bool>,
    #[serde(rename = "profile", default)]
    pub profile: Patch<String>,
    #[serde(rename = "rulebase", default)]
    pub rulebase: Patch<DecryptionRuleRulebase>,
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
    #[serde(rename = "type", default)]
    pub r#type: Patch<DecryptionRuleType>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DecryptionRuleResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "action",
            "category",
            "description",
            "destination",
            "destination_hip",
            "device",
            "disabled",
            "folder",
            "from",
            "id",
            "log_fail",
            "log_setting",
            "log_success",
            "name",
            "negate_destination",
            "negate_source",
            "profile",
            "rulebase",
            "service",
            "snippet",
            "source",
            "source_hip",
            "source_user",
            "tag",
            "to",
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
        if !self.action.is_unset() {
            map.serialize_entry("action", &self.action)?;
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
        if !self.log_fail.is_unset() {
            map.serialize_entry("log_fail", &self.log_fail)?;
        }
        if !self.log_setting.is_unset() {
            map.serialize_entry("log_setting", &self.log_setting)?;
        }
        if !self.log_success.is_unset() {
            map.serialize_entry("log_success", &self.log_success)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.negate_destination.is_unset() {
            map.serialize_entry("negate_destination", &self.negate_destination)?;
        }
        if !self.negate_source.is_unset() {
            map.serialize_entry("negate_source", &self.negate_source)?;
        }
        if !self.profile.is_unset() {
            map.serialize_entry("profile", &self.profile)?;
        }
        if !self.rulebase.is_unset() {
            map.serialize_entry("rulebase", &self.rulebase)?;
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
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DecryptionRuleResponseModel {
    pub fn builder() -> DecryptionRuleResponseModelBuilder {
        <DecryptionRuleResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DecryptionRuleResponseModelBuilder {
    action: Patch<DecryptionRuleAction>,
    category: Optional<Vec<String>>,
    description: Patch<String>,
    destination: Optional<Vec<String>>,
    destination_hip: Optional<Vec<String>>,
    device: Patch<DecryptionRuleResponseModelDevice>,
    disabled: Optional<bool>,
    folder: Patch<String>,
    from: Optional<Vec<String>>,
    id: Option<String>,
    log_fail: Patch<bool>,
    log_setting: Patch<String>,
    log_success: Patch<bool>,
    name: Option<String>,
    negate_destination: Optional<bool>,
    negate_source: Optional<bool>,
    profile: Patch<String>,
    rulebase: Patch<DecryptionRuleRulebase>,
    service: Optional<Vec<String>>,
    snippet: Patch<String>,
    source: Optional<Vec<String>>,
    source_hip: Optional<Vec<String>>,
    source_user: Optional<Vec<String>>,
    tag: Optional<Vec<String>>,
    to: Optional<Vec<String>>,
    r#type: Patch<DecryptionRuleType>,
    extensions: Extensions<JsonValue>,
}
impl DecryptionRuleResponseModelBuilder {
    pub fn action(mut self, value: Patch<DecryptionRuleAction>) -> Self {
        self.action = value;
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
    pub fn device(mut self, value: Patch<DecryptionRuleResponseModelDevice>) -> Self {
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
    pub fn log_fail(mut self, value: Patch<bool>) -> Self {
        self.log_fail = value;
        self
    }
    pub fn log_setting(mut self, value: Patch<String>) -> Self {
        self.log_setting = value;
        self
    }
    pub fn log_success(mut self, value: Patch<bool>) -> Self {
        self.log_success = value;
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
    pub fn profile(mut self, value: Patch<String>) -> Self {
        self.profile = value;
        self
    }
    pub fn rulebase(mut self, value: Patch<DecryptionRuleRulebase>) -> Self {
        self.rulebase = value;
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
    pub fn r#type(mut self, value: Patch<DecryptionRuleType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DecryptionRuleResponseModel> {
        Ok(DecryptionRuleResponseModel {
            action: self.action,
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
            log_fail: self.log_fail,
            log_setting: self.log_setting,
            log_success: self.log_success,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            negate_destination: self.negate_destination,
            negate_source: self.negate_source,
            profile: self.profile,
            rulebase: self.rulebase,
            service: self.service,
            snippet: self.snippet,
            source: self.source,
            source_hip: self.source_hip,
            source_user: self.source_user,
            tag: self.tag,
            to: self.to,
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DecryptionRuleResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DecryptionRuleResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for DecryptionRuleResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DecryptionRuleResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.decryption_rules.DecryptionRuleType`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DecryptionRuleType {
    #[serde(rename = "ssl_forward_proxy", default)]
    pub ssl_forward_proxy: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "ssl_inbound_inspection", default)]
    pub ssl_inbound_inspection: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DecryptionRuleType {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["ssl_forward_proxy", "ssl_inbound_inspection"];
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
        if !self.ssl_forward_proxy.is_unset() {
            map.serialize_entry("ssl_forward_proxy", &self.ssl_forward_proxy)?;
        }
        if !self.ssl_inbound_inspection.is_unset() {
            map.serialize_entry("ssl_inbound_inspection", &self.ssl_inbound_inspection)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DecryptionRuleType {
    pub fn builder() -> DecryptionRuleTypeBuilder {
        <DecryptionRuleTypeBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DecryptionRuleTypeBuilder {
    ssl_forward_proxy: Patch<TypedMap<JsonValue>>,
    ssl_inbound_inspection: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl DecryptionRuleTypeBuilder {
    pub fn ssl_forward_proxy(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.ssl_forward_proxy = value;
        self
    }
    pub fn ssl_inbound_inspection(mut self, value: Patch<String>) -> Self {
        self.ssl_inbound_inspection = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DecryptionRuleType> {
        Ok(DecryptionRuleType {
            ssl_forward_proxy: self.ssl_forward_proxy,
            ssl_inbound_inspection: self.ssl_inbound_inspection,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DecryptionRuleTypeBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DecryptionRuleTypeBuilder([REDACTED])")
    }
}
impl fmt::Debug for DecryptionRuleType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DecryptionRuleType([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.decryption_rules.DecryptionRuleUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DecryptionRuleUpdateModel {
    #[serde(rename = "action", default)]
    pub action: Patch<DecryptionRuleAction>,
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
    #[serde(rename = "log_fail", default)]
    pub log_fail: Patch<bool>,
    #[serde(rename = "log_setting", default)]
    pub log_setting: Patch<String>,
    #[serde(rename = "log_success", default)]
    pub log_success: Patch<bool>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "negate_destination", default)]
    pub negate_destination: Optional<bool>,
    #[serde(rename = "negate_source", default)]
    pub negate_source: Optional<bool>,
    #[serde(rename = "profile", default)]
    pub profile: Patch<String>,
    #[serde(rename = "rulebase", default)]
    pub rulebase: Patch<DecryptionRuleRulebase>,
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
    #[serde(rename = "type", default)]
    pub r#type: Patch<DecryptionRuleType>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DecryptionRuleUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "action",
            "category",
            "description",
            "destination",
            "destination_hip",
            "device",
            "disabled",
            "folder",
            "from",
            "id",
            "log_fail",
            "log_setting",
            "log_success",
            "name",
            "negate_destination",
            "negate_source",
            "profile",
            "rulebase",
            "service",
            "snippet",
            "source",
            "source_hip",
            "source_user",
            "tag",
            "to",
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
        if !self.action.is_unset() {
            map.serialize_entry("action", &self.action)?;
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
        if !self.log_fail.is_unset() {
            map.serialize_entry("log_fail", &self.log_fail)?;
        }
        if !self.log_setting.is_unset() {
            map.serialize_entry("log_setting", &self.log_setting)?;
        }
        if !self.log_success.is_unset() {
            map.serialize_entry("log_success", &self.log_success)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.negate_destination.is_unset() {
            map.serialize_entry("negate_destination", &self.negate_destination)?;
        }
        if !self.negate_source.is_unset() {
            map.serialize_entry("negate_source", &self.negate_source)?;
        }
        if !self.profile.is_unset() {
            map.serialize_entry("profile", &self.profile)?;
        }
        if !self.rulebase.is_unset() {
            map.serialize_entry("rulebase", &self.rulebase)?;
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
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DecryptionRuleUpdateModel {
    pub fn builder() -> DecryptionRuleUpdateModelBuilder {
        <DecryptionRuleUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DecryptionRuleUpdateModelBuilder {
    action: Patch<DecryptionRuleAction>,
    category: Optional<Vec<String>>,
    description: Patch<String>,
    destination: Optional<Vec<String>>,
    destination_hip: Optional<Vec<String>>,
    device: Patch<String>,
    disabled: Optional<bool>,
    folder: Patch<String>,
    from: Optional<Vec<String>>,
    id: Option<String>,
    log_fail: Patch<bool>,
    log_setting: Patch<String>,
    log_success: Patch<bool>,
    name: Option<String>,
    negate_destination: Optional<bool>,
    negate_source: Optional<bool>,
    profile: Patch<String>,
    rulebase: Patch<DecryptionRuleRulebase>,
    service: Optional<Vec<String>>,
    snippet: Patch<String>,
    source: Optional<Vec<String>>,
    source_hip: Optional<Vec<String>>,
    source_user: Optional<Vec<String>>,
    tag: Optional<Vec<String>>,
    to: Optional<Vec<String>>,
    r#type: Patch<DecryptionRuleType>,
    extensions: Extensions<JsonValue>,
}
impl DecryptionRuleUpdateModelBuilder {
    pub fn action(mut self, value: Patch<DecryptionRuleAction>) -> Self {
        self.action = value;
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
    pub fn log_fail(mut self, value: Patch<bool>) -> Self {
        self.log_fail = value;
        self
    }
    pub fn log_setting(mut self, value: Patch<String>) -> Self {
        self.log_setting = value;
        self
    }
    pub fn log_success(mut self, value: Patch<bool>) -> Self {
        self.log_success = value;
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
    pub fn profile(mut self, value: Patch<String>) -> Self {
        self.profile = value;
        self
    }
    pub fn rulebase(mut self, value: Patch<DecryptionRuleRulebase>) -> Self {
        self.rulebase = value;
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
    pub fn r#type(mut self, value: Patch<DecryptionRuleType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DecryptionRuleUpdateModel> {
        Ok(DecryptionRuleUpdateModel {
            action: self.action,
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
            log_fail: self.log_fail,
            log_setting: self.log_setting,
            log_success: self.log_success,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            negate_destination: self.negate_destination,
            negate_source: self.negate_source,
            profile: self.profile,
            rulebase: self.rulebase,
            service: self.service,
            snippet: self.snippet,
            source: self.source,
            source_hip: self.source_hip,
            source_user: self.source_user,
            tag: self.tag,
            to: self.to,
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DecryptionRuleUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DecryptionRuleUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for DecryptionRuleUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DecryptionRuleUpdateModel([REDACTED])")
    }
}
