//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.security.authentication_rules`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.security.authentication_rules.AuthenticationRuleMoveDestination`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AuthenticationRuleMoveDestination {
    Top,
    Bottom,
    Before,
    After,
    Unknown(String),
}
impl AuthenticationRuleMoveDestination {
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
impl Serialize for AuthenticationRuleMoveDestination {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for AuthenticationRuleMoveDestination {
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
impl fmt::Debug for AuthenticationRuleMoveDestination {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthenticationRuleMoveDestination([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.security.authentication_rules.AuthenticationRuleRulebase`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AuthenticationRuleRulebase {
    Pre,
    Post,
    Unknown(String),
}
impl AuthenticationRuleRulebase {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Pre => "pre",
            Self::Post => "post",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for AuthenticationRuleRulebase {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for AuthenticationRuleRulebase {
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
impl fmt::Debug for AuthenticationRuleRulebase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthenticationRuleRulebase([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.authentication_rules.AuthenticationRuleBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AuthenticationRuleBaseModel {
    #[serde(rename = "authentication_enforcement", default)]
    pub authentication_enforcement: Patch<String>,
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
    #[serde(rename = "group_tag", default)]
    pub group_tag: Patch<String>,
    #[serde(rename = "hip_profiles", default)]
    pub hip_profiles: Patch<Vec<String>>,
    #[serde(rename = "log_authentication_timeout", default)]
    pub log_authentication_timeout: Optional<bool>,
    #[serde(rename = "log_setting", default)]
    pub log_setting: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "negate_destination", default)]
    pub negate_destination: Optional<bool>,
    #[serde(rename = "negate_source", default)]
    pub negate_source: Optional<bool>,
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
    #[serde(rename = "timeout", default)]
    pub timeout: Patch<i64>,
    #[serde(rename = "to", default)]
    pub to: Optional<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AuthenticationRuleBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "authentication_enforcement",
            "category",
            "description",
            "destination",
            "destination_hip",
            "device",
            "disabled",
            "folder",
            "from",
            "group_tag",
            "hip_profiles",
            "log_authentication_timeout",
            "log_setting",
            "name",
            "negate_destination",
            "negate_source",
            "service",
            "snippet",
            "source",
            "source_hip",
            "source_user",
            "tag",
            "timeout",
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
        if !self.authentication_enforcement.is_unset() {
            map.serialize_entry(
                "authentication_enforcement",
                &self.authentication_enforcement,
            )?;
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
        if !self.group_tag.is_unset() {
            map.serialize_entry("group_tag", &self.group_tag)?;
        }
        if !self.hip_profiles.is_unset() {
            map.serialize_entry("hip_profiles", &self.hip_profiles)?;
        }
        if !self.log_authentication_timeout.is_unset() {
            map.serialize_entry(
                "log_authentication_timeout",
                &self.log_authentication_timeout,
            )?;
        }
        if !self.log_setting.is_unset() {
            map.serialize_entry("log_setting", &self.log_setting)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.negate_destination.is_unset() {
            map.serialize_entry("negate_destination", &self.negate_destination)?;
        }
        if !self.negate_source.is_unset() {
            map.serialize_entry("negate_source", &self.negate_source)?;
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
        if !self.timeout.is_unset() {
            map.serialize_entry("timeout", &self.timeout)?;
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
impl AuthenticationRuleBaseModel {
    pub fn builder() -> AuthenticationRuleBaseModelBuilder {
        <AuthenticationRuleBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AuthenticationRuleBaseModelBuilder {
    authentication_enforcement: Patch<String>,
    category: Optional<Vec<String>>,
    description: Patch<String>,
    destination: Optional<Vec<String>>,
    destination_hip: Optional<Vec<String>>,
    device: Patch<String>,
    disabled: Optional<bool>,
    folder: Patch<String>,
    from: Optional<Vec<String>>,
    group_tag: Patch<String>,
    hip_profiles: Patch<Vec<String>>,
    log_authentication_timeout: Optional<bool>,
    log_setting: Patch<String>,
    name: Option<String>,
    negate_destination: Optional<bool>,
    negate_source: Optional<bool>,
    service: Optional<Vec<String>>,
    snippet: Patch<String>,
    source: Optional<Vec<String>>,
    source_hip: Optional<Vec<String>>,
    source_user: Optional<Vec<String>>,
    tag: Optional<Vec<String>>,
    timeout: Patch<i64>,
    to: Optional<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl AuthenticationRuleBaseModelBuilder {
    pub fn authentication_enforcement(mut self, value: Patch<String>) -> Self {
        self.authentication_enforcement = value;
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
    pub fn group_tag(mut self, value: Patch<String>) -> Self {
        self.group_tag = value;
        self
    }
    pub fn hip_profiles(mut self, value: Patch<Vec<String>>) -> Self {
        self.hip_profiles = value;
        self
    }
    pub fn log_authentication_timeout(mut self, value: Optional<bool>) -> Self {
        self.log_authentication_timeout = value;
        self
    }
    pub fn log_setting(mut self, value: Patch<String>) -> Self {
        self.log_setting = value;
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
    pub fn timeout(mut self, value: Patch<i64>) -> Self {
        self.timeout = value;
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
    pub fn build(self) -> crate::Result<AuthenticationRuleBaseModel> {
        Ok(AuthenticationRuleBaseModel {
            authentication_enforcement: self.authentication_enforcement,
            category: self.category,
            description: self.description,
            destination: self.destination,
            destination_hip: self.destination_hip,
            device: self.device,
            disabled: self.disabled,
            folder: self.folder,
            from: self.from,
            group_tag: self.group_tag,
            hip_profiles: self.hip_profiles,
            log_authentication_timeout: self.log_authentication_timeout,
            log_setting: self.log_setting,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            negate_destination: self.negate_destination,
            negate_source: self.negate_source,
            service: self.service,
            snippet: self.snippet,
            source: self.source,
            source_hip: self.source_hip,
            source_user: self.source_user,
            tag: self.tag,
            timeout: self.timeout,
            to: self.to,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AuthenticationRuleBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthenticationRuleBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AuthenticationRuleBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthenticationRuleBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.authentication_rules.AuthenticationRuleCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AuthenticationRuleCreateModel {
    #[serde(rename = "authentication_enforcement", default)]
    pub authentication_enforcement: Patch<String>,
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
    #[serde(rename = "group_tag", default)]
    pub group_tag: Patch<String>,
    #[serde(rename = "hip_profiles", default)]
    pub hip_profiles: Patch<Vec<String>>,
    #[serde(rename = "log_authentication_timeout", default)]
    pub log_authentication_timeout: Optional<bool>,
    #[serde(rename = "log_setting", default)]
    pub log_setting: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "negate_destination", default)]
    pub negate_destination: Optional<bool>,
    #[serde(rename = "negate_source", default)]
    pub negate_source: Optional<bool>,
    #[serde(rename = "rulebase", default)]
    pub rulebase: Patch<AuthenticationRuleRulebase>,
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
    #[serde(rename = "timeout", default)]
    pub timeout: Patch<i64>,
    #[serde(rename = "to", default)]
    pub to: Optional<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AuthenticationRuleCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "authentication_enforcement",
            "category",
            "description",
            "destination",
            "destination_hip",
            "device",
            "disabled",
            "folder",
            "from",
            "group_tag",
            "hip_profiles",
            "log_authentication_timeout",
            "log_setting",
            "name",
            "negate_destination",
            "negate_source",
            "rulebase",
            "service",
            "snippet",
            "source",
            "source_hip",
            "source_user",
            "tag",
            "timeout",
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
        if !self.authentication_enforcement.is_unset() {
            map.serialize_entry(
                "authentication_enforcement",
                &self.authentication_enforcement,
            )?;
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
        if !self.group_tag.is_unset() {
            map.serialize_entry("group_tag", &self.group_tag)?;
        }
        if !self.hip_profiles.is_unset() {
            map.serialize_entry("hip_profiles", &self.hip_profiles)?;
        }
        if !self.log_authentication_timeout.is_unset() {
            map.serialize_entry(
                "log_authentication_timeout",
                &self.log_authentication_timeout,
            )?;
        }
        if !self.log_setting.is_unset() {
            map.serialize_entry("log_setting", &self.log_setting)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.negate_destination.is_unset() {
            map.serialize_entry("negate_destination", &self.negate_destination)?;
        }
        if !self.negate_source.is_unset() {
            map.serialize_entry("negate_source", &self.negate_source)?;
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
        if !self.timeout.is_unset() {
            map.serialize_entry("timeout", &self.timeout)?;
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
impl AuthenticationRuleCreateModel {
    pub fn builder() -> AuthenticationRuleCreateModelBuilder {
        <AuthenticationRuleCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AuthenticationRuleCreateModelBuilder {
    authentication_enforcement: Patch<String>,
    category: Optional<Vec<String>>,
    description: Patch<String>,
    destination: Optional<Vec<String>>,
    destination_hip: Optional<Vec<String>>,
    device: Patch<String>,
    disabled: Optional<bool>,
    folder: Patch<String>,
    from: Optional<Vec<String>>,
    group_tag: Patch<String>,
    hip_profiles: Patch<Vec<String>>,
    log_authentication_timeout: Optional<bool>,
    log_setting: Patch<String>,
    name: Option<String>,
    negate_destination: Optional<bool>,
    negate_source: Optional<bool>,
    rulebase: Patch<AuthenticationRuleRulebase>,
    service: Optional<Vec<String>>,
    snippet: Patch<String>,
    source: Optional<Vec<String>>,
    source_hip: Optional<Vec<String>>,
    source_user: Optional<Vec<String>>,
    tag: Optional<Vec<String>>,
    timeout: Patch<i64>,
    to: Optional<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl AuthenticationRuleCreateModelBuilder {
    pub fn authentication_enforcement(mut self, value: Patch<String>) -> Self {
        self.authentication_enforcement = value;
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
    pub fn group_tag(mut self, value: Patch<String>) -> Self {
        self.group_tag = value;
        self
    }
    pub fn hip_profiles(mut self, value: Patch<Vec<String>>) -> Self {
        self.hip_profiles = value;
        self
    }
    pub fn log_authentication_timeout(mut self, value: Optional<bool>) -> Self {
        self.log_authentication_timeout = value;
        self
    }
    pub fn log_setting(mut self, value: Patch<String>) -> Self {
        self.log_setting = value;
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
    pub fn rulebase(mut self, value: Patch<AuthenticationRuleRulebase>) -> Self {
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
    pub fn timeout(mut self, value: Patch<i64>) -> Self {
        self.timeout = value;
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
    pub fn build(self) -> crate::Result<AuthenticationRuleCreateModel> {
        Ok(AuthenticationRuleCreateModel {
            authentication_enforcement: self.authentication_enforcement,
            category: self.category,
            description: self.description,
            destination: self.destination,
            destination_hip: self.destination_hip,
            device: self.device,
            disabled: self.disabled,
            folder: self.folder,
            from: self.from,
            group_tag: self.group_tag,
            hip_profiles: self.hip_profiles,
            log_authentication_timeout: self.log_authentication_timeout,
            log_setting: self.log_setting,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            negate_destination: self.negate_destination,
            negate_source: self.negate_source,
            rulebase: self.rulebase,
            service: self.service,
            snippet: self.snippet,
            source: self.source,
            source_hip: self.source_hip,
            source_user: self.source_user,
            tag: self.tag,
            timeout: self.timeout,
            to: self.to,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AuthenticationRuleCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthenticationRuleCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AuthenticationRuleCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthenticationRuleCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.authentication_rules.AuthenticationRuleMoveModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AuthenticationRuleMoveModel {
    #[serde(rename = "destination")]
    pub destination: AuthenticationRuleMoveDestination,
    #[serde(rename = "destination_rule", default)]
    pub destination_rule: Patch<String>,
    #[serde(rename = "rulebase")]
    pub rulebase: AuthenticationRuleRulebase,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AuthenticationRuleMoveModel {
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
impl AuthenticationRuleMoveModel {
    pub fn builder() -> AuthenticationRuleMoveModelBuilder {
        <AuthenticationRuleMoveModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AuthenticationRuleMoveModelBuilder {
    destination: Option<AuthenticationRuleMoveDestination>,
    destination_rule: Patch<String>,
    rulebase: Option<AuthenticationRuleRulebase>,
    extensions: Extensions<JsonValue>,
}
impl AuthenticationRuleMoveModelBuilder {
    pub fn destination(mut self, value: AuthenticationRuleMoveDestination) -> Self {
        self.destination = Some(value);
        self
    }
    pub fn destination_rule(mut self, value: Patch<String>) -> Self {
        self.destination_rule = value;
        self
    }
    pub fn rulebase(mut self, value: AuthenticationRuleRulebase) -> Self {
        self.rulebase = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AuthenticationRuleMoveModel> {
        Ok(AuthenticationRuleMoveModel {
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
impl fmt::Debug for AuthenticationRuleMoveModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthenticationRuleMoveModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AuthenticationRuleMoveModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthenticationRuleMoveModel([REDACTED])")
    }
}

/// Native typed union derived from pan-scm-sdk 0.15.1 (`scm.models.security.authentication_rules.AuthenticationRuleResponseModel.device`).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum AuthenticationRuleResponseModelDevice {
    Map(TypedMap<JsonValue>),
    String(String),
    Unknown(JsonValue),
}
impl fmt::Debug for AuthenticationRuleResponseModelDevice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthenticationRuleResponseModelDevice([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.authentication_rules.AuthenticationRuleResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AuthenticationRuleResponseModel {
    #[serde(rename = "authentication_enforcement", default)]
    pub authentication_enforcement: Patch<String>,
    #[serde(rename = "category", default)]
    pub category: Optional<Vec<String>>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "destination", default)]
    pub destination: Optional<Vec<String>>,
    #[serde(rename = "destination_hip", default)]
    pub destination_hip: Optional<Vec<String>>,
    #[serde(rename = "device", default)]
    pub device: Patch<AuthenticationRuleResponseModelDevice>,
    #[serde(rename = "disabled", default)]
    pub disabled: Optional<bool>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "from", default)]
    pub from: Optional<Vec<String>>,
    #[serde(rename = "group_tag", default)]
    pub group_tag: Patch<String>,
    #[serde(rename = "hip_profiles", default)]
    pub hip_profiles: Patch<Vec<String>>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "log_authentication_timeout", default)]
    pub log_authentication_timeout: Optional<bool>,
    #[serde(rename = "log_setting", default)]
    pub log_setting: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "negate_destination", default)]
    pub negate_destination: Optional<bool>,
    #[serde(rename = "negate_source", default)]
    pub negate_source: Optional<bool>,
    #[serde(rename = "rulebase", default)]
    pub rulebase: Patch<AuthenticationRuleRulebase>,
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
    #[serde(rename = "timeout", default)]
    pub timeout: Patch<i64>,
    #[serde(rename = "to", default)]
    pub to: Optional<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AuthenticationRuleResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "authentication_enforcement",
            "category",
            "description",
            "destination",
            "destination_hip",
            "device",
            "disabled",
            "folder",
            "from",
            "group_tag",
            "hip_profiles",
            "id",
            "log_authentication_timeout",
            "log_setting",
            "name",
            "negate_destination",
            "negate_source",
            "rulebase",
            "service",
            "snippet",
            "source",
            "source_hip",
            "source_user",
            "tag",
            "timeout",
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
        if !self.authentication_enforcement.is_unset() {
            map.serialize_entry(
                "authentication_enforcement",
                &self.authentication_enforcement,
            )?;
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
        if !self.group_tag.is_unset() {
            map.serialize_entry("group_tag", &self.group_tag)?;
        }
        if !self.hip_profiles.is_unset() {
            map.serialize_entry("hip_profiles", &self.hip_profiles)?;
        }
        map.serialize_entry("id", &self.id)?;
        if !self.log_authentication_timeout.is_unset() {
            map.serialize_entry(
                "log_authentication_timeout",
                &self.log_authentication_timeout,
            )?;
        }
        if !self.log_setting.is_unset() {
            map.serialize_entry("log_setting", &self.log_setting)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.negate_destination.is_unset() {
            map.serialize_entry("negate_destination", &self.negate_destination)?;
        }
        if !self.negate_source.is_unset() {
            map.serialize_entry("negate_source", &self.negate_source)?;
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
        if !self.timeout.is_unset() {
            map.serialize_entry("timeout", &self.timeout)?;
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
impl AuthenticationRuleResponseModel {
    pub fn builder() -> AuthenticationRuleResponseModelBuilder {
        <AuthenticationRuleResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AuthenticationRuleResponseModelBuilder {
    authentication_enforcement: Patch<String>,
    category: Optional<Vec<String>>,
    description: Patch<String>,
    destination: Optional<Vec<String>>,
    destination_hip: Optional<Vec<String>>,
    device: Patch<AuthenticationRuleResponseModelDevice>,
    disabled: Optional<bool>,
    folder: Patch<String>,
    from: Optional<Vec<String>>,
    group_tag: Patch<String>,
    hip_profiles: Patch<Vec<String>>,
    id: Option<String>,
    log_authentication_timeout: Optional<bool>,
    log_setting: Patch<String>,
    name: Option<String>,
    negate_destination: Optional<bool>,
    negate_source: Optional<bool>,
    rulebase: Patch<AuthenticationRuleRulebase>,
    service: Optional<Vec<String>>,
    snippet: Patch<String>,
    source: Optional<Vec<String>>,
    source_hip: Optional<Vec<String>>,
    source_user: Optional<Vec<String>>,
    tag: Optional<Vec<String>>,
    timeout: Patch<i64>,
    to: Optional<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl AuthenticationRuleResponseModelBuilder {
    pub fn authentication_enforcement(mut self, value: Patch<String>) -> Self {
        self.authentication_enforcement = value;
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
    pub fn device(mut self, value: Patch<AuthenticationRuleResponseModelDevice>) -> Self {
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
    pub fn group_tag(mut self, value: Patch<String>) -> Self {
        self.group_tag = value;
        self
    }
    pub fn hip_profiles(mut self, value: Patch<Vec<String>>) -> Self {
        self.hip_profiles = value;
        self
    }
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn log_authentication_timeout(mut self, value: Optional<bool>) -> Self {
        self.log_authentication_timeout = value;
        self
    }
    pub fn log_setting(mut self, value: Patch<String>) -> Self {
        self.log_setting = value;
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
    pub fn rulebase(mut self, value: Patch<AuthenticationRuleRulebase>) -> Self {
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
    pub fn timeout(mut self, value: Patch<i64>) -> Self {
        self.timeout = value;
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
    pub fn build(self) -> crate::Result<AuthenticationRuleResponseModel> {
        Ok(AuthenticationRuleResponseModel {
            authentication_enforcement: self.authentication_enforcement,
            category: self.category,
            description: self.description,
            destination: self.destination,
            destination_hip: self.destination_hip,
            device: self.device,
            disabled: self.disabled,
            folder: self.folder,
            from: self.from,
            group_tag: self.group_tag,
            hip_profiles: self.hip_profiles,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            log_authentication_timeout: self.log_authentication_timeout,
            log_setting: self.log_setting,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            negate_destination: self.negate_destination,
            negate_source: self.negate_source,
            rulebase: self.rulebase,
            service: self.service,
            snippet: self.snippet,
            source: self.source,
            source_hip: self.source_hip,
            source_user: self.source_user,
            tag: self.tag,
            timeout: self.timeout,
            to: self.to,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AuthenticationRuleResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthenticationRuleResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AuthenticationRuleResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthenticationRuleResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.authentication_rules.AuthenticationRuleUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AuthenticationRuleUpdateModel {
    #[serde(rename = "authentication_enforcement", default)]
    pub authentication_enforcement: Patch<String>,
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
    #[serde(rename = "group_tag", default)]
    pub group_tag: Patch<String>,
    #[serde(rename = "hip_profiles", default)]
    pub hip_profiles: Patch<Vec<String>>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "log_authentication_timeout", default)]
    pub log_authentication_timeout: Optional<bool>,
    #[serde(rename = "log_setting", default)]
    pub log_setting: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "negate_destination", default)]
    pub negate_destination: Optional<bool>,
    #[serde(rename = "negate_source", default)]
    pub negate_source: Optional<bool>,
    #[serde(rename = "rulebase", default)]
    pub rulebase: Patch<AuthenticationRuleRulebase>,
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
    #[serde(rename = "timeout", default)]
    pub timeout: Patch<i64>,
    #[serde(rename = "to", default)]
    pub to: Optional<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AuthenticationRuleUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "authentication_enforcement",
            "category",
            "description",
            "destination",
            "destination_hip",
            "device",
            "disabled",
            "folder",
            "from",
            "group_tag",
            "hip_profiles",
            "id",
            "log_authentication_timeout",
            "log_setting",
            "name",
            "negate_destination",
            "negate_source",
            "rulebase",
            "service",
            "snippet",
            "source",
            "source_hip",
            "source_user",
            "tag",
            "timeout",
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
        if !self.authentication_enforcement.is_unset() {
            map.serialize_entry(
                "authentication_enforcement",
                &self.authentication_enforcement,
            )?;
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
        if !self.group_tag.is_unset() {
            map.serialize_entry("group_tag", &self.group_tag)?;
        }
        if !self.hip_profiles.is_unset() {
            map.serialize_entry("hip_profiles", &self.hip_profiles)?;
        }
        map.serialize_entry("id", &self.id)?;
        if !self.log_authentication_timeout.is_unset() {
            map.serialize_entry(
                "log_authentication_timeout",
                &self.log_authentication_timeout,
            )?;
        }
        if !self.log_setting.is_unset() {
            map.serialize_entry("log_setting", &self.log_setting)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.negate_destination.is_unset() {
            map.serialize_entry("negate_destination", &self.negate_destination)?;
        }
        if !self.negate_source.is_unset() {
            map.serialize_entry("negate_source", &self.negate_source)?;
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
        if !self.timeout.is_unset() {
            map.serialize_entry("timeout", &self.timeout)?;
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
impl AuthenticationRuleUpdateModel {
    pub fn builder() -> AuthenticationRuleUpdateModelBuilder {
        <AuthenticationRuleUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AuthenticationRuleUpdateModelBuilder {
    authentication_enforcement: Patch<String>,
    category: Optional<Vec<String>>,
    description: Patch<String>,
    destination: Optional<Vec<String>>,
    destination_hip: Optional<Vec<String>>,
    device: Patch<String>,
    disabled: Optional<bool>,
    folder: Patch<String>,
    from: Optional<Vec<String>>,
    group_tag: Patch<String>,
    hip_profiles: Patch<Vec<String>>,
    id: Option<String>,
    log_authentication_timeout: Optional<bool>,
    log_setting: Patch<String>,
    name: Option<String>,
    negate_destination: Optional<bool>,
    negate_source: Optional<bool>,
    rulebase: Patch<AuthenticationRuleRulebase>,
    service: Optional<Vec<String>>,
    snippet: Patch<String>,
    source: Optional<Vec<String>>,
    source_hip: Optional<Vec<String>>,
    source_user: Optional<Vec<String>>,
    tag: Optional<Vec<String>>,
    timeout: Patch<i64>,
    to: Optional<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl AuthenticationRuleUpdateModelBuilder {
    pub fn authentication_enforcement(mut self, value: Patch<String>) -> Self {
        self.authentication_enforcement = value;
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
    pub fn group_tag(mut self, value: Patch<String>) -> Self {
        self.group_tag = value;
        self
    }
    pub fn hip_profiles(mut self, value: Patch<Vec<String>>) -> Self {
        self.hip_profiles = value;
        self
    }
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn log_authentication_timeout(mut self, value: Optional<bool>) -> Self {
        self.log_authentication_timeout = value;
        self
    }
    pub fn log_setting(mut self, value: Patch<String>) -> Self {
        self.log_setting = value;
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
    pub fn rulebase(mut self, value: Patch<AuthenticationRuleRulebase>) -> Self {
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
    pub fn timeout(mut self, value: Patch<i64>) -> Self {
        self.timeout = value;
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
    pub fn build(self) -> crate::Result<AuthenticationRuleUpdateModel> {
        Ok(AuthenticationRuleUpdateModel {
            authentication_enforcement: self.authentication_enforcement,
            category: self.category,
            description: self.description,
            destination: self.destination,
            destination_hip: self.destination_hip,
            device: self.device,
            disabled: self.disabled,
            folder: self.folder,
            from: self.from,
            group_tag: self.group_tag,
            hip_profiles: self.hip_profiles,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            log_authentication_timeout: self.log_authentication_timeout,
            log_setting: self.log_setting,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            negate_destination: self.negate_destination,
            negate_source: self.negate_source,
            rulebase: self.rulebase,
            service: self.service,
            snippet: self.snippet,
            source: self.source,
            source_hip: self.source_hip,
            source_user: self.source_user,
            tag: self.tag,
            timeout: self.timeout,
            to: self.to,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AuthenticationRuleUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthenticationRuleUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AuthenticationRuleUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthenticationRuleUpdateModel([REDACTED])")
    }
}
