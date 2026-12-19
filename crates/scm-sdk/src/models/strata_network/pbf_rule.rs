//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.network.pbf_rule`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.pbf_rule.PbfRuleAction`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PbfRuleAction {
    #[serde(rename = "discard", default)]
    pub discard: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "forward", default)]
    pub forward: Patch<PbfRuleForward>,
    #[serde(rename = "no_pbf", default)]
    pub no_pbf: Patch<TypedMap<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PbfRuleAction {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["discard", "forward", "no_pbf"];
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
        if !self.discard.is_unset() {
            map.serialize_entry("discard", &self.discard)?;
        }
        if !self.forward.is_unset() {
            map.serialize_entry("forward", &self.forward)?;
        }
        if !self.no_pbf.is_unset() {
            map.serialize_entry("no_pbf", &self.no_pbf)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PbfRuleAction {
    pub fn builder() -> PbfRuleActionBuilder {
        <PbfRuleActionBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct PbfRuleActionBuilder {
    discard: Patch<TypedMap<JsonValue>>,
    forward: Patch<PbfRuleForward>,
    no_pbf: Patch<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl PbfRuleActionBuilder {
    pub fn discard(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.discard = value;
        self
    }
    pub fn forward(mut self, value: Patch<PbfRuleForward>) -> Self {
        self.forward = value;
        self
    }
    pub fn no_pbf(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.no_pbf = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PbfRuleAction> {
        Ok(PbfRuleAction {
            discard: self.discard,
            forward: self.forward,
            no_pbf: self.no_pbf,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for PbfRuleActionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PbfRuleActionBuilder([REDACTED])")
    }
}
impl fmt::Debug for PbfRuleAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PbfRuleAction([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.pbf_rule.PbfRuleBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PbfRuleBaseModel {
    #[serde(rename = "action", default)]
    pub action: Patch<PbfRuleAction>,
    #[serde(rename = "application", default)]
    pub application: Patch<Vec<String>>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "destination", default)]
    pub destination: Patch<Vec<String>>,
    #[serde(rename = "destination_application", default)]
    pub destination_application: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "disabled", default)]
    pub disabled: Patch<bool>,
    #[serde(rename = "enforce_symmetric_return", default)]
    pub enforce_symmetric_return: Patch<PbfRuleEnforceSymmetricReturn>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "from", default)]
    pub from: Patch<PbfRuleFrom>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "schedule", default)]
    pub schedule: Patch<String>,
    #[serde(rename = "service", default)]
    pub service: Patch<Vec<String>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "source", default)]
    pub source: Patch<Vec<String>>,
    #[serde(rename = "source_user", default)]
    pub source_user: Patch<Vec<String>>,
    #[serde(rename = "tag", default)]
    pub tag: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PbfRuleBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "action",
            "application",
            "description",
            "destination",
            "destination_application",
            "device",
            "disabled",
            "enforce_symmetric_return",
            "folder",
            "from",
            "name",
            "schedule",
            "service",
            "snippet",
            "source",
            "source_user",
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
        if !self.action.is_unset() {
            map.serialize_entry("action", &self.action)?;
        }
        if !self.application.is_unset() {
            map.serialize_entry("application", &self.application)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.destination.is_unset() {
            map.serialize_entry("destination", &self.destination)?;
        }
        if !self.destination_application.is_unset() {
            map.serialize_entry("destination_application", &self.destination_application)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.disabled.is_unset() {
            map.serialize_entry("disabled", &self.disabled)?;
        }
        if !self.enforce_symmetric_return.is_unset() {
            map.serialize_entry("enforce_symmetric_return", &self.enforce_symmetric_return)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.from.is_unset() {
            map.serialize_entry("from", &self.from)?;
        }
        map.serialize_entry("name", &self.name)?;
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
        if !self.source_user.is_unset() {
            map.serialize_entry("source_user", &self.source_user)?;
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
impl PbfRuleBaseModel {
    pub fn builder() -> PbfRuleBaseModelBuilder {
        <PbfRuleBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct PbfRuleBaseModelBuilder {
    action: Patch<PbfRuleAction>,
    application: Patch<Vec<String>>,
    description: Patch<String>,
    destination: Patch<Vec<String>>,
    destination_application: Patch<TypedMap<JsonValue>>,
    device: Patch<String>,
    disabled: Patch<bool>,
    enforce_symmetric_return: Patch<PbfRuleEnforceSymmetricReturn>,
    folder: Patch<String>,
    from: Patch<PbfRuleFrom>,
    name: Option<String>,
    schedule: Patch<String>,
    service: Patch<Vec<String>>,
    snippet: Patch<String>,
    source: Patch<Vec<String>>,
    source_user: Patch<Vec<String>>,
    tag: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl PbfRuleBaseModelBuilder {
    pub fn action(mut self, value: Patch<PbfRuleAction>) -> Self {
        self.action = value;
        self
    }
    pub fn application(mut self, value: Patch<Vec<String>>) -> Self {
        self.application = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn destination(mut self, value: Patch<Vec<String>>) -> Self {
        self.destination = value;
        self
    }
    pub fn destination_application(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.destination_application = value;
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
    pub fn enforce_symmetric_return(mut self, value: Patch<PbfRuleEnforceSymmetricReturn>) -> Self {
        self.enforce_symmetric_return = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn from(mut self, value: Patch<PbfRuleFrom>) -> Self {
        self.from = value;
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
    pub fn service(mut self, value: Patch<Vec<String>>) -> Self {
        self.service = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn source(mut self, value: Patch<Vec<String>>) -> Self {
        self.source = value;
        self
    }
    pub fn source_user(mut self, value: Patch<Vec<String>>) -> Self {
        self.source_user = value;
        self
    }
    pub fn tag(mut self, value: Patch<Vec<String>>) -> Self {
        self.tag = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PbfRuleBaseModel> {
        Ok(PbfRuleBaseModel {
            action: self.action,
            application: self.application,
            description: self.description,
            destination: self.destination,
            destination_application: self.destination_application,
            device: self.device,
            disabled: self.disabled,
            enforce_symmetric_return: self.enforce_symmetric_return,
            folder: self.folder,
            from: self.from,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            schedule: self.schedule,
            service: self.service,
            snippet: self.snippet,
            source: self.source,
            source_user: self.source_user,
            tag: self.tag,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for PbfRuleBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PbfRuleBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for PbfRuleBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PbfRuleBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.pbf_rule.PbfRuleCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PbfRuleCreateModel {
    #[serde(rename = "action", default)]
    pub action: Patch<PbfRuleAction>,
    #[serde(rename = "application", default)]
    pub application: Patch<Vec<String>>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "destination", default)]
    pub destination: Patch<Vec<String>>,
    #[serde(rename = "destination_application", default)]
    pub destination_application: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "disabled", default)]
    pub disabled: Patch<bool>,
    #[serde(rename = "enforce_symmetric_return", default)]
    pub enforce_symmetric_return: Patch<PbfRuleEnforceSymmetricReturn>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "from", default)]
    pub from: Patch<PbfRuleFrom>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "schedule", default)]
    pub schedule: Patch<String>,
    #[serde(rename = "service", default)]
    pub service: Patch<Vec<String>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "source", default)]
    pub source: Patch<Vec<String>>,
    #[serde(rename = "source_user", default)]
    pub source_user: Patch<Vec<String>>,
    #[serde(rename = "tag", default)]
    pub tag: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PbfRuleCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "action",
            "application",
            "description",
            "destination",
            "destination_application",
            "device",
            "disabled",
            "enforce_symmetric_return",
            "folder",
            "from",
            "name",
            "schedule",
            "service",
            "snippet",
            "source",
            "source_user",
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
        if !self.action.is_unset() {
            map.serialize_entry("action", &self.action)?;
        }
        if !self.application.is_unset() {
            map.serialize_entry("application", &self.application)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.destination.is_unset() {
            map.serialize_entry("destination", &self.destination)?;
        }
        if !self.destination_application.is_unset() {
            map.serialize_entry("destination_application", &self.destination_application)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.disabled.is_unset() {
            map.serialize_entry("disabled", &self.disabled)?;
        }
        if !self.enforce_symmetric_return.is_unset() {
            map.serialize_entry("enforce_symmetric_return", &self.enforce_symmetric_return)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.from.is_unset() {
            map.serialize_entry("from", &self.from)?;
        }
        map.serialize_entry("name", &self.name)?;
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
        if !self.source_user.is_unset() {
            map.serialize_entry("source_user", &self.source_user)?;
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
impl PbfRuleCreateModel {
    pub fn builder() -> PbfRuleCreateModelBuilder {
        <PbfRuleCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct PbfRuleCreateModelBuilder {
    action: Patch<PbfRuleAction>,
    application: Patch<Vec<String>>,
    description: Patch<String>,
    destination: Patch<Vec<String>>,
    destination_application: Patch<TypedMap<JsonValue>>,
    device: Patch<String>,
    disabled: Patch<bool>,
    enforce_symmetric_return: Patch<PbfRuleEnforceSymmetricReturn>,
    folder: Patch<String>,
    from: Patch<PbfRuleFrom>,
    name: Option<String>,
    schedule: Patch<String>,
    service: Patch<Vec<String>>,
    snippet: Patch<String>,
    source: Patch<Vec<String>>,
    source_user: Patch<Vec<String>>,
    tag: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl PbfRuleCreateModelBuilder {
    pub fn action(mut self, value: Patch<PbfRuleAction>) -> Self {
        self.action = value;
        self
    }
    pub fn application(mut self, value: Patch<Vec<String>>) -> Self {
        self.application = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn destination(mut self, value: Patch<Vec<String>>) -> Self {
        self.destination = value;
        self
    }
    pub fn destination_application(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.destination_application = value;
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
    pub fn enforce_symmetric_return(mut self, value: Patch<PbfRuleEnforceSymmetricReturn>) -> Self {
        self.enforce_symmetric_return = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn from(mut self, value: Patch<PbfRuleFrom>) -> Self {
        self.from = value;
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
    pub fn service(mut self, value: Patch<Vec<String>>) -> Self {
        self.service = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn source(mut self, value: Patch<Vec<String>>) -> Self {
        self.source = value;
        self
    }
    pub fn source_user(mut self, value: Patch<Vec<String>>) -> Self {
        self.source_user = value;
        self
    }
    pub fn tag(mut self, value: Patch<Vec<String>>) -> Self {
        self.tag = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PbfRuleCreateModel> {
        Ok(PbfRuleCreateModel {
            action: self.action,
            application: self.application,
            description: self.description,
            destination: self.destination,
            destination_application: self.destination_application,
            device: self.device,
            disabled: self.disabled,
            enforce_symmetric_return: self.enforce_symmetric_return,
            folder: self.folder,
            from: self.from,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            schedule: self.schedule,
            service: self.service,
            snippet: self.snippet,
            source: self.source,
            source_user: self.source_user,
            tag: self.tag,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for PbfRuleCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PbfRuleCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for PbfRuleCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PbfRuleCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.pbf_rule.PbfRuleEnforceSymmetricReturn`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PbfRuleEnforceSymmetricReturn {
    #[serde(rename = "enabled", default)]
    pub enabled: Patch<bool>,
    #[serde(rename = "nexthop_address_list", default)]
    pub nexthop_address_list: Patch<Vec<PbfRuleNexthopAddress>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PbfRuleEnforceSymmetricReturn {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["enabled", "nexthop_address_list"];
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
        if !self.enabled.is_unset() {
            map.serialize_entry("enabled", &self.enabled)?;
        }
        if !self.nexthop_address_list.is_unset() {
            map.serialize_entry("nexthop_address_list", &self.nexthop_address_list)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PbfRuleEnforceSymmetricReturn {
    pub fn builder() -> PbfRuleEnforceSymmetricReturnBuilder {
        <PbfRuleEnforceSymmetricReturnBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct PbfRuleEnforceSymmetricReturnBuilder {
    enabled: Patch<bool>,
    nexthop_address_list: Patch<Vec<PbfRuleNexthopAddress>>,
    extensions: Extensions<JsonValue>,
}
impl PbfRuleEnforceSymmetricReturnBuilder {
    pub fn enabled(mut self, value: Patch<bool>) -> Self {
        self.enabled = value;
        self
    }
    pub fn nexthop_address_list(mut self, value: Patch<Vec<PbfRuleNexthopAddress>>) -> Self {
        self.nexthop_address_list = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PbfRuleEnforceSymmetricReturn> {
        Ok(PbfRuleEnforceSymmetricReturn {
            enabled: self.enabled,
            nexthop_address_list: self.nexthop_address_list,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for PbfRuleEnforceSymmetricReturnBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PbfRuleEnforceSymmetricReturnBuilder([REDACTED])")
    }
}
impl fmt::Debug for PbfRuleEnforceSymmetricReturn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PbfRuleEnforceSymmetricReturn([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.pbf_rule.PbfRuleForward`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PbfRuleForward {
    #[serde(rename = "egress_interface", default)]
    pub egress_interface: Patch<String>,
    #[serde(rename = "monitor", default)]
    pub monitor: Patch<PbfRuleForwardMonitor>,
    #[serde(rename = "nexthop", default)]
    pub nexthop: Patch<PbfRuleForwardNexthop>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PbfRuleForward {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["egress_interface", "monitor", "nexthop"];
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
        if !self.egress_interface.is_unset() {
            map.serialize_entry("egress_interface", &self.egress_interface)?;
        }
        if !self.monitor.is_unset() {
            map.serialize_entry("monitor", &self.monitor)?;
        }
        if !self.nexthop.is_unset() {
            map.serialize_entry("nexthop", &self.nexthop)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PbfRuleForward {
    pub fn builder() -> PbfRuleForwardBuilder {
        <PbfRuleForwardBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct PbfRuleForwardBuilder {
    egress_interface: Patch<String>,
    monitor: Patch<PbfRuleForwardMonitor>,
    nexthop: Patch<PbfRuleForwardNexthop>,
    extensions: Extensions<JsonValue>,
}
impl PbfRuleForwardBuilder {
    pub fn egress_interface(mut self, value: Patch<String>) -> Self {
        self.egress_interface = value;
        self
    }
    pub fn monitor(mut self, value: Patch<PbfRuleForwardMonitor>) -> Self {
        self.monitor = value;
        self
    }
    pub fn nexthop(mut self, value: Patch<PbfRuleForwardNexthop>) -> Self {
        self.nexthop = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PbfRuleForward> {
        Ok(PbfRuleForward {
            egress_interface: self.egress_interface,
            monitor: self.monitor,
            nexthop: self.nexthop,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for PbfRuleForwardBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PbfRuleForwardBuilder([REDACTED])")
    }
}
impl fmt::Debug for PbfRuleForward {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PbfRuleForward([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.pbf_rule.PbfRuleForwardMonitor`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PbfRuleForwardMonitor {
    #[serde(rename = "disable_if_unreachable", default)]
    pub disable_if_unreachable: Patch<bool>,
    #[serde(rename = "ip_address", default)]
    pub ip_address: Patch<String>,
    #[serde(rename = "profile", default)]
    pub profile: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PbfRuleForwardMonitor {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["disable_if_unreachable", "ip_address", "profile"];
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
        if !self.disable_if_unreachable.is_unset() {
            map.serialize_entry("disable_if_unreachable", &self.disable_if_unreachable)?;
        }
        if !self.ip_address.is_unset() {
            map.serialize_entry("ip_address", &self.ip_address)?;
        }
        if !self.profile.is_unset() {
            map.serialize_entry("profile", &self.profile)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PbfRuleForwardMonitor {
    pub fn builder() -> PbfRuleForwardMonitorBuilder {
        <PbfRuleForwardMonitorBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct PbfRuleForwardMonitorBuilder {
    disable_if_unreachable: Patch<bool>,
    ip_address: Patch<String>,
    profile: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl PbfRuleForwardMonitorBuilder {
    pub fn disable_if_unreachable(mut self, value: Patch<bool>) -> Self {
        self.disable_if_unreachable = value;
        self
    }
    pub fn ip_address(mut self, value: Patch<String>) -> Self {
        self.ip_address = value;
        self
    }
    pub fn profile(mut self, value: Patch<String>) -> Self {
        self.profile = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PbfRuleForwardMonitor> {
        Ok(PbfRuleForwardMonitor {
            disable_if_unreachable: self.disable_if_unreachable,
            ip_address: self.ip_address,
            profile: self.profile,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for PbfRuleForwardMonitorBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PbfRuleForwardMonitorBuilder([REDACTED])")
    }
}
impl fmt::Debug for PbfRuleForwardMonitor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PbfRuleForwardMonitor([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.pbf_rule.PbfRuleForwardNexthop`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PbfRuleForwardNexthop {
    #[serde(rename = "fqdn", default)]
    pub fqdn: Patch<String>,
    #[serde(rename = "ip_address", default)]
    pub ip_address: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PbfRuleForwardNexthop {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["fqdn", "ip_address"];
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
        if !self.fqdn.is_unset() {
            map.serialize_entry("fqdn", &self.fqdn)?;
        }
        if !self.ip_address.is_unset() {
            map.serialize_entry("ip_address", &self.ip_address)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PbfRuleForwardNexthop {
    pub fn builder() -> PbfRuleForwardNexthopBuilder {
        <PbfRuleForwardNexthopBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct PbfRuleForwardNexthopBuilder {
    fqdn: Patch<String>,
    ip_address: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl PbfRuleForwardNexthopBuilder {
    pub fn fqdn(mut self, value: Patch<String>) -> Self {
        self.fqdn = value;
        self
    }
    pub fn ip_address(mut self, value: Patch<String>) -> Self {
        self.ip_address = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PbfRuleForwardNexthop> {
        Ok(PbfRuleForwardNexthop {
            fqdn: self.fqdn,
            ip_address: self.ip_address,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for PbfRuleForwardNexthopBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PbfRuleForwardNexthopBuilder([REDACTED])")
    }
}
impl fmt::Debug for PbfRuleForwardNexthop {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PbfRuleForwardNexthop([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.pbf_rule.PbfRuleFrom`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PbfRuleFrom {
    #[serde(rename = "interface", default)]
    pub interface: Patch<Vec<String>>,
    #[serde(rename = "zone", default)]
    pub zone: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PbfRuleFrom {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["interface", "zone"];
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
        if !self.interface.is_unset() {
            map.serialize_entry("interface", &self.interface)?;
        }
        if !self.zone.is_unset() {
            map.serialize_entry("zone", &self.zone)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PbfRuleFrom {
    pub fn builder() -> PbfRuleFromBuilder {
        <PbfRuleFromBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct PbfRuleFromBuilder {
    interface: Patch<Vec<String>>,
    zone: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl PbfRuleFromBuilder {
    pub fn interface(mut self, value: Patch<Vec<String>>) -> Self {
        self.interface = value;
        self
    }
    pub fn zone(mut self, value: Patch<Vec<String>>) -> Self {
        self.zone = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PbfRuleFrom> {
        Ok(PbfRuleFrom {
            interface: self.interface,
            zone: self.zone,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for PbfRuleFromBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PbfRuleFromBuilder([REDACTED])")
    }
}
impl fmt::Debug for PbfRuleFrom {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PbfRuleFrom([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.pbf_rule.PbfRuleNexthopAddress`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PbfRuleNexthopAddress {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PbfRuleNexthopAddress {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name"];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PbfRuleNexthopAddress {
    pub fn builder() -> PbfRuleNexthopAddressBuilder {
        <PbfRuleNexthopAddressBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct PbfRuleNexthopAddressBuilder {
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl PbfRuleNexthopAddressBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PbfRuleNexthopAddress> {
        Ok(PbfRuleNexthopAddress {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for PbfRuleNexthopAddressBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PbfRuleNexthopAddressBuilder([REDACTED])")
    }
}
impl fmt::Debug for PbfRuleNexthopAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PbfRuleNexthopAddress([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.pbf_rule.PbfRuleResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PbfRuleResponseModel {
    #[serde(rename = "action", default)]
    pub action: Patch<PbfRuleAction>,
    #[serde(rename = "application", default)]
    pub application: Patch<Vec<String>>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "destination", default)]
    pub destination: Patch<Vec<String>>,
    #[serde(rename = "destination_application", default)]
    pub destination_application: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "disabled", default)]
    pub disabled: Patch<bool>,
    #[serde(rename = "enforce_symmetric_return", default)]
    pub enforce_symmetric_return: Patch<PbfRuleEnforceSymmetricReturn>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "from", default)]
    pub from: Patch<PbfRuleFrom>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "schedule", default)]
    pub schedule: Patch<String>,
    #[serde(rename = "service", default)]
    pub service: Patch<Vec<String>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "source", default)]
    pub source: Patch<Vec<String>>,
    #[serde(rename = "source_user", default)]
    pub source_user: Patch<Vec<String>>,
    #[serde(rename = "tag", default)]
    pub tag: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PbfRuleResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "action",
            "application",
            "description",
            "destination",
            "destination_application",
            "device",
            "disabled",
            "enforce_symmetric_return",
            "folder",
            "from",
            "id",
            "name",
            "schedule",
            "service",
            "snippet",
            "source",
            "source_user",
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
        if !self.action.is_unset() {
            map.serialize_entry("action", &self.action)?;
        }
        if !self.application.is_unset() {
            map.serialize_entry("application", &self.application)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.destination.is_unset() {
            map.serialize_entry("destination", &self.destination)?;
        }
        if !self.destination_application.is_unset() {
            map.serialize_entry("destination_application", &self.destination_application)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.disabled.is_unset() {
            map.serialize_entry("disabled", &self.disabled)?;
        }
        if !self.enforce_symmetric_return.is_unset() {
            map.serialize_entry("enforce_symmetric_return", &self.enforce_symmetric_return)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.from.is_unset() {
            map.serialize_entry("from", &self.from)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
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
        if !self.source_user.is_unset() {
            map.serialize_entry("source_user", &self.source_user)?;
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
impl PbfRuleResponseModel {
    pub fn builder() -> PbfRuleResponseModelBuilder {
        <PbfRuleResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct PbfRuleResponseModelBuilder {
    action: Patch<PbfRuleAction>,
    application: Patch<Vec<String>>,
    description: Patch<String>,
    destination: Patch<Vec<String>>,
    destination_application: Patch<TypedMap<JsonValue>>,
    device: Patch<String>,
    disabled: Patch<bool>,
    enforce_symmetric_return: Patch<PbfRuleEnforceSymmetricReturn>,
    folder: Patch<String>,
    from: Patch<PbfRuleFrom>,
    id: Option<String>,
    name: Option<String>,
    schedule: Patch<String>,
    service: Patch<Vec<String>>,
    snippet: Patch<String>,
    source: Patch<Vec<String>>,
    source_user: Patch<Vec<String>>,
    tag: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl PbfRuleResponseModelBuilder {
    pub fn action(mut self, value: Patch<PbfRuleAction>) -> Self {
        self.action = value;
        self
    }
    pub fn application(mut self, value: Patch<Vec<String>>) -> Self {
        self.application = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn destination(mut self, value: Patch<Vec<String>>) -> Self {
        self.destination = value;
        self
    }
    pub fn destination_application(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.destination_application = value;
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
    pub fn enforce_symmetric_return(mut self, value: Patch<PbfRuleEnforceSymmetricReturn>) -> Self {
        self.enforce_symmetric_return = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn from(mut self, value: Patch<PbfRuleFrom>) -> Self {
        self.from = value;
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
    pub fn service(mut self, value: Patch<Vec<String>>) -> Self {
        self.service = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn source(mut self, value: Patch<Vec<String>>) -> Self {
        self.source = value;
        self
    }
    pub fn source_user(mut self, value: Patch<Vec<String>>) -> Self {
        self.source_user = value;
        self
    }
    pub fn tag(mut self, value: Patch<Vec<String>>) -> Self {
        self.tag = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PbfRuleResponseModel> {
        Ok(PbfRuleResponseModel {
            action: self.action,
            application: self.application,
            description: self.description,
            destination: self.destination,
            destination_application: self.destination_application,
            device: self.device,
            disabled: self.disabled,
            enforce_symmetric_return: self.enforce_symmetric_return,
            folder: self.folder,
            from: self.from,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            schedule: self.schedule,
            service: self.service,
            snippet: self.snippet,
            source: self.source,
            source_user: self.source_user,
            tag: self.tag,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for PbfRuleResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PbfRuleResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for PbfRuleResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PbfRuleResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.pbf_rule.PbfRuleUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PbfRuleUpdateModel {
    #[serde(rename = "action", default)]
    pub action: Patch<PbfRuleAction>,
    #[serde(rename = "application", default)]
    pub application: Patch<Vec<String>>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "destination", default)]
    pub destination: Patch<Vec<String>>,
    #[serde(rename = "destination_application", default)]
    pub destination_application: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "disabled", default)]
    pub disabled: Patch<bool>,
    #[serde(rename = "enforce_symmetric_return", default)]
    pub enforce_symmetric_return: Patch<PbfRuleEnforceSymmetricReturn>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "from", default)]
    pub from: Patch<PbfRuleFrom>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "schedule", default)]
    pub schedule: Patch<String>,
    #[serde(rename = "service", default)]
    pub service: Patch<Vec<String>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "source", default)]
    pub source: Patch<Vec<String>>,
    #[serde(rename = "source_user", default)]
    pub source_user: Patch<Vec<String>>,
    #[serde(rename = "tag", default)]
    pub tag: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PbfRuleUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "action",
            "application",
            "description",
            "destination",
            "destination_application",
            "device",
            "disabled",
            "enforce_symmetric_return",
            "folder",
            "from",
            "id",
            "name",
            "schedule",
            "service",
            "snippet",
            "source",
            "source_user",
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
        if !self.action.is_unset() {
            map.serialize_entry("action", &self.action)?;
        }
        if !self.application.is_unset() {
            map.serialize_entry("application", &self.application)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.destination.is_unset() {
            map.serialize_entry("destination", &self.destination)?;
        }
        if !self.destination_application.is_unset() {
            map.serialize_entry("destination_application", &self.destination_application)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.disabled.is_unset() {
            map.serialize_entry("disabled", &self.disabled)?;
        }
        if !self.enforce_symmetric_return.is_unset() {
            map.serialize_entry("enforce_symmetric_return", &self.enforce_symmetric_return)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.from.is_unset() {
            map.serialize_entry("from", &self.from)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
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
        if !self.source_user.is_unset() {
            map.serialize_entry("source_user", &self.source_user)?;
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
impl PbfRuleUpdateModel {
    pub fn builder() -> PbfRuleUpdateModelBuilder {
        <PbfRuleUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct PbfRuleUpdateModelBuilder {
    action: Patch<PbfRuleAction>,
    application: Patch<Vec<String>>,
    description: Patch<String>,
    destination: Patch<Vec<String>>,
    destination_application: Patch<TypedMap<JsonValue>>,
    device: Patch<String>,
    disabled: Patch<bool>,
    enforce_symmetric_return: Patch<PbfRuleEnforceSymmetricReturn>,
    folder: Patch<String>,
    from: Patch<PbfRuleFrom>,
    id: Option<String>,
    name: Option<String>,
    schedule: Patch<String>,
    service: Patch<Vec<String>>,
    snippet: Patch<String>,
    source: Patch<Vec<String>>,
    source_user: Patch<Vec<String>>,
    tag: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl PbfRuleUpdateModelBuilder {
    pub fn action(mut self, value: Patch<PbfRuleAction>) -> Self {
        self.action = value;
        self
    }
    pub fn application(mut self, value: Patch<Vec<String>>) -> Self {
        self.application = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn destination(mut self, value: Patch<Vec<String>>) -> Self {
        self.destination = value;
        self
    }
    pub fn destination_application(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.destination_application = value;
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
    pub fn enforce_symmetric_return(mut self, value: Patch<PbfRuleEnforceSymmetricReturn>) -> Self {
        self.enforce_symmetric_return = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn from(mut self, value: Patch<PbfRuleFrom>) -> Self {
        self.from = value;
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
    pub fn service(mut self, value: Patch<Vec<String>>) -> Self {
        self.service = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn source(mut self, value: Patch<Vec<String>>) -> Self {
        self.source = value;
        self
    }
    pub fn source_user(mut self, value: Patch<Vec<String>>) -> Self {
        self.source_user = value;
        self
    }
    pub fn tag(mut self, value: Patch<Vec<String>>) -> Self {
        self.tag = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PbfRuleUpdateModel> {
        Ok(PbfRuleUpdateModel {
            action: self.action,
            application: self.application,
            description: self.description,
            destination: self.destination,
            destination_application: self.destination_application,
            device: self.device,
            disabled: self.disabled,
            enforce_symmetric_return: self.enforce_symmetric_return,
            folder: self.folder,
            from: self.from,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            schedule: self.schedule,
            service: self.service,
            snippet: self.snippet,
            source: self.source,
            source_user: self.source_user,
            tag: self.tag,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for PbfRuleUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PbfRuleUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for PbfRuleUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PbfRuleUpdateModel([REDACTED])")
    }
}
