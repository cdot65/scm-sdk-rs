//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.objects.schedules`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.schedules.DailyScheduleModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DailyScheduleModel {
    #[serde(rename = "daily")]
    pub daily: Vec<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DailyScheduleModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["daily"];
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
        map.serialize_entry("daily", &self.daily)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DailyScheduleModel {
    pub fn builder() -> DailyScheduleModelBuilder {
        <DailyScheduleModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DailyScheduleModelBuilder {
    daily: Option<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl DailyScheduleModelBuilder {
    pub fn daily(mut self, value: Vec<String>) -> Self {
        self.daily = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DailyScheduleModel> {
        Ok(DailyScheduleModel {
            daily: self
                .daily
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DailyScheduleModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DailyScheduleModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for DailyScheduleModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DailyScheduleModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.schedules.NonRecurringScheduleModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct NonRecurringScheduleModel {
    #[serde(rename = "non_recurring")]
    pub non_recurring: Vec<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for NonRecurringScheduleModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["non_recurring"];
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
        map.serialize_entry("non_recurring", &self.non_recurring)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl NonRecurringScheduleModel {
    pub fn builder() -> NonRecurringScheduleModelBuilder {
        <NonRecurringScheduleModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct NonRecurringScheduleModelBuilder {
    non_recurring: Option<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl NonRecurringScheduleModelBuilder {
    pub fn non_recurring(mut self, value: Vec<String>) -> Self {
        self.non_recurring = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<NonRecurringScheduleModel> {
        Ok(NonRecurringScheduleModel {
            non_recurring: self
                .non_recurring
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for NonRecurringScheduleModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NonRecurringScheduleModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for NonRecurringScheduleModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NonRecurringScheduleModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.schedules.RecurringScheduleModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RecurringScheduleModel {
    #[serde(rename = "daily", default)]
    pub daily: Patch<Vec<String>>,
    #[serde(rename = "weekly", default)]
    pub weekly: Patch<WeeklyScheduleModel>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RecurringScheduleModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["daily", "weekly"];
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
        if !self.daily.is_unset() {
            map.serialize_entry("daily", &self.daily)?;
        }
        if !self.weekly.is_unset() {
            map.serialize_entry("weekly", &self.weekly)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RecurringScheduleModel {
    pub fn builder() -> RecurringScheduleModelBuilder {
        <RecurringScheduleModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RecurringScheduleModelBuilder {
    daily: Patch<Vec<String>>,
    weekly: Patch<WeeklyScheduleModel>,
    extensions: Extensions<JsonValue>,
}
impl RecurringScheduleModelBuilder {
    pub fn daily(mut self, value: Patch<Vec<String>>) -> Self {
        self.daily = value;
        self
    }
    pub fn weekly(mut self, value: Patch<WeeklyScheduleModel>) -> Self {
        self.weekly = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RecurringScheduleModel> {
        Ok(RecurringScheduleModel {
            daily: self.daily,
            weekly: self.weekly,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RecurringScheduleModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RecurringScheduleModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for RecurringScheduleModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RecurringScheduleModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.schedules.ScheduleBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ScheduleBaseModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "schedule_type")]
    pub schedule_type: ScheduleTypeModel,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ScheduleBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["device", "folder", "name", "schedule_type", "snippet"];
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
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("schedule_type", &self.schedule_type)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ScheduleBaseModel {
    pub fn builder() -> ScheduleBaseModelBuilder {
        <ScheduleBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ScheduleBaseModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    name: Option<String>,
    schedule_type: Option<ScheduleTypeModel>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl ScheduleBaseModelBuilder {
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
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
    pub fn schedule_type(mut self, value: ScheduleTypeModel) -> Self {
        self.schedule_type = Some(value);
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
    pub fn build(self) -> crate::Result<ScheduleBaseModel> {
        Ok(ScheduleBaseModel {
            device: self.device,
            folder: self.folder,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            schedule_type: self
                .schedule_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ScheduleBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScheduleBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ScheduleBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScheduleBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.schedules.ScheduleCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ScheduleCreateModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "schedule_type")]
    pub schedule_type: ScheduleTypeModel,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ScheduleCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["device", "folder", "name", "schedule_type", "snippet"];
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
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("schedule_type", &self.schedule_type)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ScheduleCreateModel {
    pub fn builder() -> ScheduleCreateModelBuilder {
        <ScheduleCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ScheduleCreateModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    name: Option<String>,
    schedule_type: Option<ScheduleTypeModel>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl ScheduleCreateModelBuilder {
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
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
    pub fn schedule_type(mut self, value: ScheduleTypeModel) -> Self {
        self.schedule_type = Some(value);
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
    pub fn build(self) -> crate::Result<ScheduleCreateModel> {
        Ok(ScheduleCreateModel {
            device: self.device,
            folder: self.folder,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            schedule_type: self
                .schedule_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ScheduleCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScheduleCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ScheduleCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScheduleCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.schedules.ScheduleResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ScheduleResponseModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "schedule_type")]
    pub schedule_type: ScheduleTypeModel,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ScheduleResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["device", "folder", "id", "name", "schedule_type", "snippet"];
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
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("schedule_type", &self.schedule_type)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ScheduleResponseModel {
    pub fn builder() -> ScheduleResponseModelBuilder {
        <ScheduleResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ScheduleResponseModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    name: Option<String>,
    schedule_type: Option<ScheduleTypeModel>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl ScheduleResponseModelBuilder {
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
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn schedule_type(mut self, value: ScheduleTypeModel) -> Self {
        self.schedule_type = Some(value);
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
    pub fn build(self) -> crate::Result<ScheduleResponseModel> {
        Ok(ScheduleResponseModel {
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            schedule_type: self
                .schedule_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ScheduleResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScheduleResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ScheduleResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScheduleResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.schedules.ScheduleTypeModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ScheduleTypeModel {
    #[serde(rename = "non_recurring", default)]
    pub non_recurring: Patch<Vec<String>>,
    #[serde(rename = "recurring", default)]
    pub recurring: Patch<RecurringScheduleModel>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ScheduleTypeModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["non_recurring", "recurring"];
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
        if !self.non_recurring.is_unset() {
            map.serialize_entry("non_recurring", &self.non_recurring)?;
        }
        if !self.recurring.is_unset() {
            map.serialize_entry("recurring", &self.recurring)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ScheduleTypeModel {
    pub fn builder() -> ScheduleTypeModelBuilder {
        <ScheduleTypeModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ScheduleTypeModelBuilder {
    non_recurring: Patch<Vec<String>>,
    recurring: Patch<RecurringScheduleModel>,
    extensions: Extensions<JsonValue>,
}
impl ScheduleTypeModelBuilder {
    pub fn non_recurring(mut self, value: Patch<Vec<String>>) -> Self {
        self.non_recurring = value;
        self
    }
    pub fn recurring(mut self, value: Patch<RecurringScheduleModel>) -> Self {
        self.recurring = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ScheduleTypeModel> {
        Ok(ScheduleTypeModel {
            non_recurring: self.non_recurring,
            recurring: self.recurring,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ScheduleTypeModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScheduleTypeModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ScheduleTypeModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScheduleTypeModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.schedules.ScheduleUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ScheduleUpdateModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "schedule_type")]
    pub schedule_type: ScheduleTypeModel,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ScheduleUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["device", "folder", "id", "name", "schedule_type", "snippet"];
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
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("schedule_type", &self.schedule_type)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ScheduleUpdateModel {
    pub fn builder() -> ScheduleUpdateModelBuilder {
        <ScheduleUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ScheduleUpdateModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    name: Option<String>,
    schedule_type: Option<ScheduleTypeModel>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl ScheduleUpdateModelBuilder {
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
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn schedule_type(mut self, value: ScheduleTypeModel) -> Self {
        self.schedule_type = Some(value);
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
    pub fn build(self) -> crate::Result<ScheduleUpdateModel> {
        Ok(ScheduleUpdateModel {
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            schedule_type: self
                .schedule_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ScheduleUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScheduleUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ScheduleUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScheduleUpdateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.schedules.WeeklyScheduleModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct WeeklyScheduleModel {
    #[serde(rename = "friday", default)]
    pub friday: Patch<Vec<String>>,
    #[serde(rename = "monday", default)]
    pub monday: Patch<Vec<String>>,
    #[serde(rename = "saturday", default)]
    pub saturday: Patch<Vec<String>>,
    #[serde(rename = "sunday", default)]
    pub sunday: Patch<Vec<String>>,
    #[serde(rename = "thursday", default)]
    pub thursday: Patch<Vec<String>>,
    #[serde(rename = "tuesday", default)]
    pub tuesday: Patch<Vec<String>>,
    #[serde(rename = "wednesday", default)]
    pub wednesday: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for WeeklyScheduleModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "friday",
            "monday",
            "saturday",
            "sunday",
            "thursday",
            "tuesday",
            "wednesday",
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
        if !self.friday.is_unset() {
            map.serialize_entry("friday", &self.friday)?;
        }
        if !self.monday.is_unset() {
            map.serialize_entry("monday", &self.monday)?;
        }
        if !self.saturday.is_unset() {
            map.serialize_entry("saturday", &self.saturday)?;
        }
        if !self.sunday.is_unset() {
            map.serialize_entry("sunday", &self.sunday)?;
        }
        if !self.thursday.is_unset() {
            map.serialize_entry("thursday", &self.thursday)?;
        }
        if !self.tuesday.is_unset() {
            map.serialize_entry("tuesday", &self.tuesday)?;
        }
        if !self.wednesday.is_unset() {
            map.serialize_entry("wednesday", &self.wednesday)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl WeeklyScheduleModel {
    pub fn builder() -> WeeklyScheduleModelBuilder {
        <WeeklyScheduleModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct WeeklyScheduleModelBuilder {
    friday: Patch<Vec<String>>,
    monday: Patch<Vec<String>>,
    saturday: Patch<Vec<String>>,
    sunday: Patch<Vec<String>>,
    thursday: Patch<Vec<String>>,
    tuesday: Patch<Vec<String>>,
    wednesday: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl WeeklyScheduleModelBuilder {
    pub fn friday(mut self, value: Patch<Vec<String>>) -> Self {
        self.friday = value;
        self
    }
    pub fn monday(mut self, value: Patch<Vec<String>>) -> Self {
        self.monday = value;
        self
    }
    pub fn saturday(mut self, value: Patch<Vec<String>>) -> Self {
        self.saturday = value;
        self
    }
    pub fn sunday(mut self, value: Patch<Vec<String>>) -> Self {
        self.sunday = value;
        self
    }
    pub fn thursday(mut self, value: Patch<Vec<String>>) -> Self {
        self.thursday = value;
        self
    }
    pub fn tuesday(mut self, value: Patch<Vec<String>>) -> Self {
        self.tuesday = value;
        self
    }
    pub fn wednesday(mut self, value: Patch<Vec<String>>) -> Self {
        self.wednesday = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<WeeklyScheduleModel> {
        Ok(WeeklyScheduleModel {
            friday: self.friday,
            monday: self.monday,
            saturday: self.saturday,
            sunday: self.sunday,
            thursday: self.thursday,
            tuesday: self.tuesday,
            wednesday: self.wednesday,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for WeeklyScheduleModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WeeklyScheduleModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for WeeklyScheduleModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WeeklyScheduleModel([REDACTED])")
    }
}
