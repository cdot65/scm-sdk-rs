//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.objects.auto_tag_actions`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.auto_tag_actions.ActionModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ActionModel {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "type", default)]
    pub r#type: Patch<ActionTypeModel>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ActionModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "type"];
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
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ActionModel {
    pub fn builder() -> ActionModelBuilder {
        <ActionModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ActionModelBuilder {
    name: Option<String>,
    r#type: Patch<ActionTypeModel>,
    extensions: Extensions<JsonValue>,
}
impl ActionModelBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn r#type(mut self, value: Patch<ActionTypeModel>) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ActionModel> {
        Ok(ActionModel {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ActionModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ActionModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ActionModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ActionModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.auto_tag_actions.ActionTypeModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ActionTypeModel {
    #[serde(rename = "tagging", default)]
    pub tagging: Patch<TaggingModel>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ActionTypeModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["tagging"];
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
        if !self.tagging.is_unset() {
            map.serialize_entry("tagging", &self.tagging)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ActionTypeModel {
    pub fn builder() -> ActionTypeModelBuilder {
        <ActionTypeModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ActionTypeModelBuilder {
    tagging: Patch<TaggingModel>,
    extensions: Extensions<JsonValue>,
}
impl ActionTypeModelBuilder {
    pub fn tagging(mut self, value: Patch<TaggingModel>) -> Self {
        self.tagging = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ActionTypeModel> {
        Ok(ActionTypeModel {
            tagging: self.tagging,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ActionTypeModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ActionTypeModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ActionTypeModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ActionTypeModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.auto_tag_actions.AutoTagActionBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AutoTagActionBaseModel {
    #[serde(rename = "actions", default)]
    pub actions: Patch<Vec<ActionModel>>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "filter", default)]
    pub filter: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "log_type", default)]
    pub log_type: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "quarantine", default)]
    pub quarantine: Patch<bool>,
    #[serde(rename = "send_to_panorama", default)]
    pub send_to_panorama: Patch<bool>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AutoTagActionBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "actions",
            "description",
            "device",
            "filter",
            "folder",
            "log_type",
            "name",
            "quarantine",
            "send_to_panorama",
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
        if !self.actions.is_unset() {
            map.serialize_entry("actions", &self.actions)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.filter.is_unset() {
            map.serialize_entry("filter", &self.filter)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.log_type.is_unset() {
            map.serialize_entry("log_type", &self.log_type)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.quarantine.is_unset() {
            map.serialize_entry("quarantine", &self.quarantine)?;
        }
        if !self.send_to_panorama.is_unset() {
            map.serialize_entry("send_to_panorama", &self.send_to_panorama)?;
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
impl AutoTagActionBaseModel {
    pub fn builder() -> AutoTagActionBaseModelBuilder {
        <AutoTagActionBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AutoTagActionBaseModelBuilder {
    actions: Patch<Vec<ActionModel>>,
    description: Patch<String>,
    device: Patch<String>,
    filter: Patch<String>,
    folder: Patch<String>,
    log_type: Patch<String>,
    name: Option<String>,
    quarantine: Patch<bool>,
    send_to_panorama: Patch<bool>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl AutoTagActionBaseModelBuilder {
    pub fn actions(mut self, value: Patch<Vec<ActionModel>>) -> Self {
        self.actions = value;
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
    pub fn filter(mut self, value: Patch<String>) -> Self {
        self.filter = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn log_type(mut self, value: Patch<String>) -> Self {
        self.log_type = value;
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
    pub fn send_to_panorama(mut self, value: Patch<bool>) -> Self {
        self.send_to_panorama = value;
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
    pub fn build(self) -> crate::Result<AutoTagActionBaseModel> {
        Ok(AutoTagActionBaseModel {
            actions: self.actions,
            description: self.description,
            device: self.device,
            filter: self.filter,
            folder: self.folder,
            log_type: self.log_type,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            quarantine: self.quarantine,
            send_to_panorama: self.send_to_panorama,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AutoTagActionBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AutoTagActionBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AutoTagActionBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AutoTagActionBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.auto_tag_actions.AutoTagActionCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AutoTagActionCreateModel {
    #[serde(rename = "actions", default)]
    pub actions: Patch<Vec<ActionModel>>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "filter", default)]
    pub filter: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "log_type", default)]
    pub log_type: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "quarantine", default)]
    pub quarantine: Patch<bool>,
    #[serde(rename = "send_to_panorama", default)]
    pub send_to_panorama: Patch<bool>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AutoTagActionCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "actions",
            "description",
            "device",
            "filter",
            "folder",
            "log_type",
            "name",
            "quarantine",
            "send_to_panorama",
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
        if !self.actions.is_unset() {
            map.serialize_entry("actions", &self.actions)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.filter.is_unset() {
            map.serialize_entry("filter", &self.filter)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.log_type.is_unset() {
            map.serialize_entry("log_type", &self.log_type)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.quarantine.is_unset() {
            map.serialize_entry("quarantine", &self.quarantine)?;
        }
        if !self.send_to_panorama.is_unset() {
            map.serialize_entry("send_to_panorama", &self.send_to_panorama)?;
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
impl AutoTagActionCreateModel {
    pub fn builder() -> AutoTagActionCreateModelBuilder {
        <AutoTagActionCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AutoTagActionCreateModelBuilder {
    actions: Patch<Vec<ActionModel>>,
    description: Patch<String>,
    device: Patch<String>,
    filter: Patch<String>,
    folder: Patch<String>,
    log_type: Patch<String>,
    name: Option<String>,
    quarantine: Patch<bool>,
    send_to_panorama: Patch<bool>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl AutoTagActionCreateModelBuilder {
    pub fn actions(mut self, value: Patch<Vec<ActionModel>>) -> Self {
        self.actions = value;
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
    pub fn filter(mut self, value: Patch<String>) -> Self {
        self.filter = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn log_type(mut self, value: Patch<String>) -> Self {
        self.log_type = value;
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
    pub fn send_to_panorama(mut self, value: Patch<bool>) -> Self {
        self.send_to_panorama = value;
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
    pub fn build(self) -> crate::Result<AutoTagActionCreateModel> {
        Ok(AutoTagActionCreateModel {
            actions: self.actions,
            description: self.description,
            device: self.device,
            filter: self.filter,
            folder: self.folder,
            log_type: self.log_type,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            quarantine: self.quarantine,
            send_to_panorama: self.send_to_panorama,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AutoTagActionCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AutoTagActionCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AutoTagActionCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AutoTagActionCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.auto_tag_actions.AutoTagActionResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AutoTagActionResponseModel {
    #[serde(rename = "actions", default)]
    pub actions: Patch<Vec<ActionModel>>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "filter", default)]
    pub filter: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "log_type", default)]
    pub log_type: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "quarantine", default)]
    pub quarantine: Patch<bool>,
    #[serde(rename = "send_to_panorama", default)]
    pub send_to_panorama: Patch<bool>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AutoTagActionResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "actions",
            "description",
            "device",
            "filter",
            "folder",
            "id",
            "log_type",
            "name",
            "quarantine",
            "send_to_panorama",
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
        if !self.actions.is_unset() {
            map.serialize_entry("actions", &self.actions)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.filter.is_unset() {
            map.serialize_entry("filter", &self.filter)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        if !self.log_type.is_unset() {
            map.serialize_entry("log_type", &self.log_type)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.quarantine.is_unset() {
            map.serialize_entry("quarantine", &self.quarantine)?;
        }
        if !self.send_to_panorama.is_unset() {
            map.serialize_entry("send_to_panorama", &self.send_to_panorama)?;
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
impl AutoTagActionResponseModel {
    pub fn builder() -> AutoTagActionResponseModelBuilder {
        <AutoTagActionResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AutoTagActionResponseModelBuilder {
    actions: Patch<Vec<ActionModel>>,
    description: Patch<String>,
    device: Patch<String>,
    filter: Patch<String>,
    folder: Patch<String>,
    id: Patch<String>,
    log_type: Patch<String>,
    name: Option<String>,
    quarantine: Patch<bool>,
    send_to_panorama: Patch<bool>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl AutoTagActionResponseModelBuilder {
    pub fn actions(mut self, value: Patch<Vec<ActionModel>>) -> Self {
        self.actions = value;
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
    pub fn filter(mut self, value: Patch<String>) -> Self {
        self.filter = value;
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
    pub fn log_type(mut self, value: Patch<String>) -> Self {
        self.log_type = value;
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
    pub fn send_to_panorama(mut self, value: Patch<bool>) -> Self {
        self.send_to_panorama = value;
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
    pub fn build(self) -> crate::Result<AutoTagActionResponseModel> {
        Ok(AutoTagActionResponseModel {
            actions: self.actions,
            description: self.description,
            device: self.device,
            filter: self.filter,
            folder: self.folder,
            id: self.id,
            log_type: self.log_type,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            quarantine: self.quarantine,
            send_to_panorama: self.send_to_panorama,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AutoTagActionResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AutoTagActionResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AutoTagActionResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AutoTagActionResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.auto_tag_actions.AutoTagActionUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AutoTagActionUpdateModel {
    #[serde(rename = "actions", default)]
    pub actions: Patch<Vec<ActionModel>>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "filter", default)]
    pub filter: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "log_type", default)]
    pub log_type: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "quarantine", default)]
    pub quarantine: Patch<bool>,
    #[serde(rename = "send_to_panorama", default)]
    pub send_to_panorama: Patch<bool>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AutoTagActionUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "actions",
            "description",
            "device",
            "filter",
            "folder",
            "id",
            "log_type",
            "name",
            "quarantine",
            "send_to_panorama",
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
        if !self.actions.is_unset() {
            map.serialize_entry("actions", &self.actions)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.filter.is_unset() {
            map.serialize_entry("filter", &self.filter)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        if !self.log_type.is_unset() {
            map.serialize_entry("log_type", &self.log_type)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.quarantine.is_unset() {
            map.serialize_entry("quarantine", &self.quarantine)?;
        }
        if !self.send_to_panorama.is_unset() {
            map.serialize_entry("send_to_panorama", &self.send_to_panorama)?;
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
impl AutoTagActionUpdateModel {
    pub fn builder() -> AutoTagActionUpdateModelBuilder {
        <AutoTagActionUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AutoTagActionUpdateModelBuilder {
    actions: Patch<Vec<ActionModel>>,
    description: Patch<String>,
    device: Patch<String>,
    filter: Patch<String>,
    folder: Patch<String>,
    id: Patch<String>,
    log_type: Patch<String>,
    name: Option<String>,
    quarantine: Patch<bool>,
    send_to_panorama: Patch<bool>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl AutoTagActionUpdateModelBuilder {
    pub fn actions(mut self, value: Patch<Vec<ActionModel>>) -> Self {
        self.actions = value;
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
    pub fn filter(mut self, value: Patch<String>) -> Self {
        self.filter = value;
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
    pub fn log_type(mut self, value: Patch<String>) -> Self {
        self.log_type = value;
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
    pub fn send_to_panorama(mut self, value: Patch<bool>) -> Self {
        self.send_to_panorama = value;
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
    pub fn build(self) -> crate::Result<AutoTagActionUpdateModel> {
        Ok(AutoTagActionUpdateModel {
            actions: self.actions,
            description: self.description,
            device: self.device,
            filter: self.filter,
            folder: self.folder,
            id: self.id,
            log_type: self.log_type,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            quarantine: self.quarantine,
            send_to_panorama: self.send_to_panorama,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AutoTagActionUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AutoTagActionUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AutoTagActionUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AutoTagActionUpdateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.auto_tag_actions.TaggingModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TaggingModel {
    #[serde(rename = "action", default)]
    pub action: Patch<String>,
    #[serde(rename = "tags", default)]
    pub tags: Patch<Vec<String>>,
    #[serde(rename = "target", default)]
    pub target: Patch<String>,
    #[serde(rename = "timeout", default)]
    pub timeout: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TaggingModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["action", "tags", "target", "timeout"];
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
        if !self.tags.is_unset() {
            map.serialize_entry("tags", &self.tags)?;
        }
        if !self.target.is_unset() {
            map.serialize_entry("target", &self.target)?;
        }
        if !self.timeout.is_unset() {
            map.serialize_entry("timeout", &self.timeout)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TaggingModel {
    pub fn builder() -> TaggingModelBuilder {
        <TaggingModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct TaggingModelBuilder {
    action: Patch<String>,
    tags: Patch<Vec<String>>,
    target: Patch<String>,
    timeout: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl TaggingModelBuilder {
    pub fn action(mut self, value: Patch<String>) -> Self {
        self.action = value;
        self
    }
    pub fn tags(mut self, value: Patch<Vec<String>>) -> Self {
        self.tags = value;
        self
    }
    pub fn target(mut self, value: Patch<String>) -> Self {
        self.target = value;
        self
    }
    pub fn timeout(mut self, value: Patch<i64>) -> Self {
        self.timeout = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TaggingModel> {
        Ok(TaggingModel {
            action: self.action,
            tags: self.tags,
            target: self.target,
            timeout: self.timeout,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for TaggingModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TaggingModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for TaggingModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TaggingModel([REDACTED])")
    }
}
