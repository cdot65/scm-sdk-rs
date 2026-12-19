//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.objects.external_dynamic_lists`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.external_dynamic_lists.DailyModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DailyModel {
    #[serde(rename = "at", default)]
    pub at: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DailyModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["at"];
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
        if !self.at.is_unset() {
            map.serialize_entry("at", &self.at)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DailyModel {
    pub fn builder() -> DailyModelBuilder {
        <DailyModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DailyModelBuilder {
    at: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl DailyModelBuilder {
    pub fn at(mut self, value: Optional<String>) -> Self {
        self.at = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DailyModel> {
        Ok(DailyModel {
            at: self.at,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DailyModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DailyModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for DailyModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DailyModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.external_dynamic_lists.MonthlyModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct MonthlyModel {
    #[serde(rename = "at", default)]
    pub at: Optional<String>,
    #[serde(rename = "day_of_month")]
    pub day_of_month: i64,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for MonthlyModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["at", "day_of_month"];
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
        if !self.at.is_unset() {
            map.serialize_entry("at", &self.at)?;
        }
        map.serialize_entry("day_of_month", &self.day_of_month)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl MonthlyModel {
    pub fn builder() -> MonthlyModelBuilder {
        <MonthlyModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct MonthlyModelBuilder {
    at: Optional<String>,
    day_of_month: Option<i64>,
    extensions: Extensions<JsonValue>,
}
impl MonthlyModelBuilder {
    pub fn at(mut self, value: Optional<String>) -> Self {
        self.at = value;
        self
    }
    pub fn day_of_month(mut self, value: i64) -> Self {
        self.day_of_month = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<MonthlyModel> {
        Ok(MonthlyModel {
            at: self.at,
            day_of_month: self
                .day_of_month
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for MonthlyModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MonthlyModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for MonthlyModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MonthlyModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.external_dynamic_lists.WeeklyModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct WeeklyModel {
    #[serde(rename = "at", default)]
    pub at: Optional<String>,
    #[serde(rename = "day_of_week")]
    pub day_of_week: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for WeeklyModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["at", "day_of_week"];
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
        if !self.at.is_unset() {
            map.serialize_entry("at", &self.at)?;
        }
        map.serialize_entry("day_of_week", &self.day_of_week)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl WeeklyModel {
    pub fn builder() -> WeeklyModelBuilder {
        <WeeklyModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct WeeklyModelBuilder {
    at: Optional<String>,
    day_of_week: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl WeeklyModelBuilder {
    pub fn at(mut self, value: Optional<String>) -> Self {
        self.at = value;
        self
    }
    pub fn day_of_week(mut self, value: String) -> Self {
        self.day_of_week = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<WeeklyModel> {
        Ok(WeeklyModel {
            at: self.at,
            day_of_week: self
                .day_of_week
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for WeeklyModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WeeklyModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for WeeklyModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WeeklyModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.external_dynamic_lists.AuthModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AuthModel {
    #[serde(rename = "password")]
    pub password: String,
    #[serde(rename = "username")]
    pub username: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AuthModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["password", "username"];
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
        map.serialize_entry("password", &self.password)?;
        map.serialize_entry("username", &self.username)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AuthModel {
    pub fn builder() -> AuthModelBuilder {
        <AuthModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AuthModelBuilder {
    password: Option<String>,
    username: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl AuthModelBuilder {
    pub fn password(mut self, value: String) -> Self {
        self.password = Some(value);
        self
    }
    pub fn username(mut self, value: String) -> Self {
        self.username = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AuthModel> {
        Ok(AuthModel {
            password: self
                .password
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            username: self
                .username
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AuthModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AuthModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.external_dynamic_lists.DailyRecurringModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DailyRecurringModel {
    #[serde(rename = "daily")]
    pub daily: DailyModel,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DailyRecurringModel {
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
impl DailyRecurringModel {
    pub fn builder() -> DailyRecurringModelBuilder {
        <DailyRecurringModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DailyRecurringModelBuilder {
    daily: Option<DailyModel>,
    extensions: Extensions<JsonValue>,
}
impl DailyRecurringModelBuilder {
    pub fn daily(mut self, value: DailyModel) -> Self {
        self.daily = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DailyRecurringModel> {
        Ok(DailyRecurringModel {
            daily: self
                .daily
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DailyRecurringModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DailyRecurringModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for DailyRecurringModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DailyRecurringModel([REDACTED])")
    }
}

/// Native typed union derived from pan-scm-sdk 0.15.1 (`scm.models.objects.external_dynamic_lists.DomainModel.recurring`).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum DomainModelRecurring {
    FiveMinuteRecurringModel(FiveMinuteRecurringModel),
    HourlyRecurringModel(HourlyRecurringModel),
    DailyRecurringModel(DailyRecurringModel),
    WeeklyRecurringModel(WeeklyRecurringModel),
    MonthlyRecurringModel(MonthlyRecurringModel),
    Unknown(JsonValue),
}
impl fmt::Debug for DomainModelRecurring {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DomainModelRecurring([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.external_dynamic_lists.DomainModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DomainModel {
    #[serde(rename = "auth", default)]
    pub auth: Patch<AuthModel>,
    #[serde(rename = "certificate_profile", default)]
    pub certificate_profile: Patch<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "exception_list", default)]
    pub exception_list: Patch<Vec<String>>,
    #[serde(rename = "expand_domain", default)]
    pub expand_domain: Patch<bool>,
    #[serde(rename = "recurring")]
    pub recurring: DomainModelRecurring,
    #[serde(rename = "url", default)]
    pub url: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DomainModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "auth",
            "certificate_profile",
            "description",
            "exception_list",
            "expand_domain",
            "recurring",
            "url",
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
        if !self.auth.is_unset() {
            map.serialize_entry("auth", &self.auth)?;
        }
        if !self.certificate_profile.is_unset() {
            map.serialize_entry("certificate_profile", &self.certificate_profile)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.exception_list.is_unset() {
            map.serialize_entry("exception_list", &self.exception_list)?;
        }
        if !self.expand_domain.is_unset() {
            map.serialize_entry("expand_domain", &self.expand_domain)?;
        }
        map.serialize_entry("recurring", &self.recurring)?;
        if !self.url.is_unset() {
            map.serialize_entry("url", &self.url)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DomainModel {
    pub fn builder() -> DomainModelBuilder {
        <DomainModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DomainModelBuilder {
    auth: Patch<AuthModel>,
    certificate_profile: Patch<String>,
    description: Patch<String>,
    exception_list: Patch<Vec<String>>,
    expand_domain: Patch<bool>,
    recurring: Option<DomainModelRecurring>,
    url: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl DomainModelBuilder {
    pub fn auth(mut self, value: Patch<AuthModel>) -> Self {
        self.auth = value;
        self
    }
    pub fn certificate_profile(mut self, value: Patch<String>) -> Self {
        self.certificate_profile = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn exception_list(mut self, value: Patch<Vec<String>>) -> Self {
        self.exception_list = value;
        self
    }
    pub fn expand_domain(mut self, value: Patch<bool>) -> Self {
        self.expand_domain = value;
        self
    }
    pub fn recurring(mut self, value: DomainModelRecurring) -> Self {
        self.recurring = Some(value);
        self
    }
    pub fn url(mut self, value: Optional<String>) -> Self {
        self.url = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DomainModel> {
        Ok(DomainModel {
            auth: self.auth,
            certificate_profile: self.certificate_profile,
            description: self.description,
            exception_list: self.exception_list,
            expand_domain: self.expand_domain,
            recurring: self
                .recurring
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            url: self.url,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DomainModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DomainModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for DomainModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DomainModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.external_dynamic_lists.DomainType`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DomainType {
    #[serde(rename = "domain")]
    pub domain: DomainModel,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DomainType {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["domain"];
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
        map.serialize_entry("domain", &self.domain)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DomainType {
    pub fn builder() -> DomainTypeBuilder {
        <DomainTypeBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DomainTypeBuilder {
    domain: Option<DomainModel>,
    extensions: Extensions<JsonValue>,
}
impl DomainTypeBuilder {
    pub fn domain(mut self, value: DomainModel) -> Self {
        self.domain = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DomainType> {
        Ok(DomainType {
            domain: self
                .domain
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DomainTypeBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DomainTypeBuilder([REDACTED])")
    }
}
impl fmt::Debug for DomainType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DomainType([REDACTED])")
    }
}

/// Native typed union derived from pan-scm-sdk 0.15.1 (`scm.models.objects.external_dynamic_lists.ExternalDynamicListsBaseModel.type`).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum ExternalDynamicListsBaseModelType {
    PredefinedIpType(PredefinedIpType),
    PredefinedUrlType(PredefinedUrlType),
    IpType(IpType),
    DomainType(DomainType),
    UrlType(UrlType),
    ImsiType(ImsiType),
    ImeiType(ImeiType),
    Unknown(JsonValue),
}
impl fmt::Debug for ExternalDynamicListsBaseModelType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ExternalDynamicListsBaseModelType([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.external_dynamic_lists.ExternalDynamicListsBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ExternalDynamicListsBaseModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "type", default)]
    pub r#type: Patch<ExternalDynamicListsBaseModelType>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ExternalDynamicListsBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["device", "folder", "name", "snippet", "type"];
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
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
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
impl ExternalDynamicListsBaseModel {
    pub fn builder() -> ExternalDynamicListsBaseModelBuilder {
        <ExternalDynamicListsBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ExternalDynamicListsBaseModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    name: Option<String>,
    snippet: Patch<String>,
    r#type: Patch<ExternalDynamicListsBaseModelType>,
    extensions: Extensions<JsonValue>,
}
impl ExternalDynamicListsBaseModelBuilder {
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
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn r#type(mut self, value: Patch<ExternalDynamicListsBaseModelType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ExternalDynamicListsBaseModel> {
        Ok(ExternalDynamicListsBaseModel {
            device: self.device,
            folder: self.folder,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ExternalDynamicListsBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ExternalDynamicListsBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ExternalDynamicListsBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ExternalDynamicListsBaseModel([REDACTED])")
    }
}

/// Native typed union derived from pan-scm-sdk 0.15.1 (`scm.models.objects.external_dynamic_lists.ExternalDynamicListsCreateModel.type`).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum ExternalDynamicListsCreateModelType {
    PredefinedIpType(PredefinedIpType),
    PredefinedUrlType(PredefinedUrlType),
    IpType(IpType),
    DomainType(DomainType),
    UrlType(UrlType),
    ImsiType(ImsiType),
    ImeiType(ImeiType),
    Unknown(JsonValue),
}
impl fmt::Debug for ExternalDynamicListsCreateModelType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ExternalDynamicListsCreateModelType([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.external_dynamic_lists.ExternalDynamicListsCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ExternalDynamicListsCreateModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "type", default)]
    pub r#type: Patch<ExternalDynamicListsCreateModelType>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ExternalDynamicListsCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["device", "folder", "name", "snippet", "type"];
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
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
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
impl ExternalDynamicListsCreateModel {
    pub fn builder() -> ExternalDynamicListsCreateModelBuilder {
        <ExternalDynamicListsCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ExternalDynamicListsCreateModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    name: Option<String>,
    snippet: Patch<String>,
    r#type: Patch<ExternalDynamicListsCreateModelType>,
    extensions: Extensions<JsonValue>,
}
impl ExternalDynamicListsCreateModelBuilder {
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
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn r#type(mut self, value: Patch<ExternalDynamicListsCreateModelType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ExternalDynamicListsCreateModel> {
        Ok(ExternalDynamicListsCreateModel {
            device: self.device,
            folder: self.folder,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ExternalDynamicListsCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ExternalDynamicListsCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ExternalDynamicListsCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ExternalDynamicListsCreateModel([REDACTED])")
    }
}

/// Native typed union derived from pan-scm-sdk 0.15.1 (`scm.models.objects.external_dynamic_lists.ExternalDynamicListsResponseModel.type`).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum ExternalDynamicListsResponseModelType {
    PredefinedIpType(PredefinedIpType),
    PredefinedUrlType(PredefinedUrlType),
    IpType(IpType),
    DomainType(DomainType),
    UrlType(UrlType),
    ImsiType(ImsiType),
    ImeiType(ImeiType),
    Unknown(JsonValue),
}
impl fmt::Debug for ExternalDynamicListsResponseModelType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ExternalDynamicListsResponseModelType([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.external_dynamic_lists.ExternalDynamicListsResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ExternalDynamicListsResponseModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "display_name", default)]
    pub display_name: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "override_id", default)]
    pub override_id: Patch<String>,
    #[serde(rename = "override_loc", default)]
    pub override_loc: Patch<String>,
    #[serde(rename = "override_type", default)]
    pub override_type: Patch<String>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "type", default)]
    pub r#type: Patch<ExternalDynamicListsResponseModelType>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ExternalDynamicListsResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device",
            "display_name",
            "folder",
            "id",
            "name",
            "override_id",
            "override_loc",
            "override_type",
            "snippet",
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
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.display_name.is_unset() {
            map.serialize_entry("display_name", &self.display_name)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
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
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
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
impl ExternalDynamicListsResponseModel {
    pub fn builder() -> ExternalDynamicListsResponseModelBuilder {
        <ExternalDynamicListsResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ExternalDynamicListsResponseModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    display_name: Patch<String>,
    folder: Patch<String>,
    id: Patch<String>,
    name: Option<String>,
    override_id: Patch<String>,
    override_loc: Patch<String>,
    override_type: Patch<String>,
    snippet: Patch<String>,
    r#type: Patch<ExternalDynamicListsResponseModelType>,
    extensions: Extensions<JsonValue>,
}
impl ExternalDynamicListsResponseModelBuilder {
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn display_name(mut self, value: Patch<String>) -> Self {
        self.display_name = value;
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
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn r#type(mut self, value: Patch<ExternalDynamicListsResponseModelType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ExternalDynamicListsResponseModel> {
        Ok(ExternalDynamicListsResponseModel {
            description: self.description,
            device: self.device,
            display_name: self.display_name,
            folder: self.folder,
            id: self.id,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            override_id: self.override_id,
            override_loc: self.override_loc,
            override_type: self.override_type,
            snippet: self.snippet,
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ExternalDynamicListsResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ExternalDynamicListsResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ExternalDynamicListsResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ExternalDynamicListsResponseModel([REDACTED])")
    }
}

/// Native typed union derived from pan-scm-sdk 0.15.1 (`scm.models.objects.external_dynamic_lists.ExternalDynamicListsUpdateModel.type`).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum ExternalDynamicListsUpdateModelType {
    PredefinedIpType(PredefinedIpType),
    PredefinedUrlType(PredefinedUrlType),
    IpType(IpType),
    DomainType(DomainType),
    UrlType(UrlType),
    ImsiType(ImsiType),
    ImeiType(ImeiType),
    Unknown(JsonValue),
}
impl fmt::Debug for ExternalDynamicListsUpdateModelType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ExternalDynamicListsUpdateModelType([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.external_dynamic_lists.ExternalDynamicListsUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ExternalDynamicListsUpdateModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "type", default)]
    pub r#type: Patch<ExternalDynamicListsUpdateModelType>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ExternalDynamicListsUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["device", "folder", "id", "name", "snippet", "type"];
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
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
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
impl ExternalDynamicListsUpdateModel {
    pub fn builder() -> ExternalDynamicListsUpdateModelBuilder {
        <ExternalDynamicListsUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ExternalDynamicListsUpdateModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    id: Patch<String>,
    name: Option<String>,
    snippet: Patch<String>,
    r#type: Patch<ExternalDynamicListsUpdateModelType>,
    extensions: Extensions<JsonValue>,
}
impl ExternalDynamicListsUpdateModelBuilder {
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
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
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn r#type(mut self, value: Patch<ExternalDynamicListsUpdateModelType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ExternalDynamicListsUpdateModel> {
        Ok(ExternalDynamicListsUpdateModel {
            device: self.device,
            folder: self.folder,
            id: self.id,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ExternalDynamicListsUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ExternalDynamicListsUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ExternalDynamicListsUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ExternalDynamicListsUpdateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.external_dynamic_lists.FiveMinuteRecurringModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct FiveMinuteRecurringModel {
    #[serde(rename = "five_minute")]
    pub five_minute: TypedMap<JsonValue>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for FiveMinuteRecurringModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["five_minute"];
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
        map.serialize_entry("five_minute", &self.five_minute)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl FiveMinuteRecurringModel {
    pub fn builder() -> FiveMinuteRecurringModelBuilder {
        <FiveMinuteRecurringModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct FiveMinuteRecurringModelBuilder {
    five_minute: Option<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl FiveMinuteRecurringModelBuilder {
    pub fn five_minute(mut self, value: TypedMap<JsonValue>) -> Self {
        self.five_minute = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<FiveMinuteRecurringModel> {
        Ok(FiveMinuteRecurringModel {
            five_minute: self
                .five_minute
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for FiveMinuteRecurringModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FiveMinuteRecurringModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for FiveMinuteRecurringModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FiveMinuteRecurringModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.external_dynamic_lists.HourlyRecurringModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct HourlyRecurringModel {
    #[serde(rename = "hourly")]
    pub hourly: TypedMap<JsonValue>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for HourlyRecurringModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["hourly"];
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
        map.serialize_entry("hourly", &self.hourly)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl HourlyRecurringModel {
    pub fn builder() -> HourlyRecurringModelBuilder {
        <HourlyRecurringModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct HourlyRecurringModelBuilder {
    hourly: Option<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl HourlyRecurringModelBuilder {
    pub fn hourly(mut self, value: TypedMap<JsonValue>) -> Self {
        self.hourly = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<HourlyRecurringModel> {
        Ok(HourlyRecurringModel {
            hourly: self
                .hourly
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for HourlyRecurringModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HourlyRecurringModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for HourlyRecurringModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HourlyRecurringModel([REDACTED])")
    }
}

/// Native typed union derived from pan-scm-sdk 0.15.1 (`scm.models.objects.external_dynamic_lists.ImeiModel.recurring`).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum ImeiModelRecurring {
    FiveMinuteRecurringModel(FiveMinuteRecurringModel),
    HourlyRecurringModel(HourlyRecurringModel),
    DailyRecurringModel(DailyRecurringModel),
    WeeklyRecurringModel(WeeklyRecurringModel),
    MonthlyRecurringModel(MonthlyRecurringModel),
    Unknown(JsonValue),
}
impl fmt::Debug for ImeiModelRecurring {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ImeiModelRecurring([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.external_dynamic_lists.ImeiModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ImeiModel {
    #[serde(rename = "auth", default)]
    pub auth: Patch<AuthModel>,
    #[serde(rename = "certificate_profile", default)]
    pub certificate_profile: Patch<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "exception_list", default)]
    pub exception_list: Patch<Vec<String>>,
    #[serde(rename = "recurring")]
    pub recurring: ImeiModelRecurring,
    #[serde(rename = "url", default)]
    pub url: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ImeiModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "auth",
            "certificate_profile",
            "description",
            "exception_list",
            "recurring",
            "url",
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
        if !self.auth.is_unset() {
            map.serialize_entry("auth", &self.auth)?;
        }
        if !self.certificate_profile.is_unset() {
            map.serialize_entry("certificate_profile", &self.certificate_profile)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.exception_list.is_unset() {
            map.serialize_entry("exception_list", &self.exception_list)?;
        }
        map.serialize_entry("recurring", &self.recurring)?;
        if !self.url.is_unset() {
            map.serialize_entry("url", &self.url)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ImeiModel {
    pub fn builder() -> ImeiModelBuilder {
        <ImeiModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ImeiModelBuilder {
    auth: Patch<AuthModel>,
    certificate_profile: Patch<String>,
    description: Patch<String>,
    exception_list: Patch<Vec<String>>,
    recurring: Option<ImeiModelRecurring>,
    url: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl ImeiModelBuilder {
    pub fn auth(mut self, value: Patch<AuthModel>) -> Self {
        self.auth = value;
        self
    }
    pub fn certificate_profile(mut self, value: Patch<String>) -> Self {
        self.certificate_profile = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn exception_list(mut self, value: Patch<Vec<String>>) -> Self {
        self.exception_list = value;
        self
    }
    pub fn recurring(mut self, value: ImeiModelRecurring) -> Self {
        self.recurring = Some(value);
        self
    }
    pub fn url(mut self, value: Optional<String>) -> Self {
        self.url = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ImeiModel> {
        Ok(ImeiModel {
            auth: self.auth,
            certificate_profile: self.certificate_profile,
            description: self.description,
            exception_list: self.exception_list,
            recurring: self
                .recurring
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            url: self.url,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ImeiModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ImeiModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ImeiModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ImeiModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.external_dynamic_lists.ImeiType`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ImeiType {
    #[serde(rename = "imei")]
    pub imei: ImeiModel,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ImeiType {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["imei"];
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
        map.serialize_entry("imei", &self.imei)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ImeiType {
    pub fn builder() -> ImeiTypeBuilder {
        <ImeiTypeBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ImeiTypeBuilder {
    imei: Option<ImeiModel>,
    extensions: Extensions<JsonValue>,
}
impl ImeiTypeBuilder {
    pub fn imei(mut self, value: ImeiModel) -> Self {
        self.imei = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ImeiType> {
        Ok(ImeiType {
            imei: self
                .imei
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ImeiTypeBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ImeiTypeBuilder([REDACTED])")
    }
}
impl fmt::Debug for ImeiType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ImeiType([REDACTED])")
    }
}

/// Native typed union derived from pan-scm-sdk 0.15.1 (`scm.models.objects.external_dynamic_lists.ImsiModel.recurring`).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum ImsiModelRecurring {
    FiveMinuteRecurringModel(FiveMinuteRecurringModel),
    HourlyRecurringModel(HourlyRecurringModel),
    DailyRecurringModel(DailyRecurringModel),
    WeeklyRecurringModel(WeeklyRecurringModel),
    MonthlyRecurringModel(MonthlyRecurringModel),
    Unknown(JsonValue),
}
impl fmt::Debug for ImsiModelRecurring {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ImsiModelRecurring([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.external_dynamic_lists.ImsiModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ImsiModel {
    #[serde(rename = "auth", default)]
    pub auth: Patch<AuthModel>,
    #[serde(rename = "certificate_profile", default)]
    pub certificate_profile: Patch<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "exception_list", default)]
    pub exception_list: Patch<Vec<String>>,
    #[serde(rename = "recurring")]
    pub recurring: ImsiModelRecurring,
    #[serde(rename = "url", default)]
    pub url: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ImsiModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "auth",
            "certificate_profile",
            "description",
            "exception_list",
            "recurring",
            "url",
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
        if !self.auth.is_unset() {
            map.serialize_entry("auth", &self.auth)?;
        }
        if !self.certificate_profile.is_unset() {
            map.serialize_entry("certificate_profile", &self.certificate_profile)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.exception_list.is_unset() {
            map.serialize_entry("exception_list", &self.exception_list)?;
        }
        map.serialize_entry("recurring", &self.recurring)?;
        if !self.url.is_unset() {
            map.serialize_entry("url", &self.url)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ImsiModel {
    pub fn builder() -> ImsiModelBuilder {
        <ImsiModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ImsiModelBuilder {
    auth: Patch<AuthModel>,
    certificate_profile: Patch<String>,
    description: Patch<String>,
    exception_list: Patch<Vec<String>>,
    recurring: Option<ImsiModelRecurring>,
    url: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl ImsiModelBuilder {
    pub fn auth(mut self, value: Patch<AuthModel>) -> Self {
        self.auth = value;
        self
    }
    pub fn certificate_profile(mut self, value: Patch<String>) -> Self {
        self.certificate_profile = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn exception_list(mut self, value: Patch<Vec<String>>) -> Self {
        self.exception_list = value;
        self
    }
    pub fn recurring(mut self, value: ImsiModelRecurring) -> Self {
        self.recurring = Some(value);
        self
    }
    pub fn url(mut self, value: Optional<String>) -> Self {
        self.url = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ImsiModel> {
        Ok(ImsiModel {
            auth: self.auth,
            certificate_profile: self.certificate_profile,
            description: self.description,
            exception_list: self.exception_list,
            recurring: self
                .recurring
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            url: self.url,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ImsiModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ImsiModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ImsiModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ImsiModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.external_dynamic_lists.ImsiType`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ImsiType {
    #[serde(rename = "imsi")]
    pub imsi: ImsiModel,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ImsiType {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["imsi"];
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
        map.serialize_entry("imsi", &self.imsi)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ImsiType {
    pub fn builder() -> ImsiTypeBuilder {
        <ImsiTypeBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ImsiTypeBuilder {
    imsi: Option<ImsiModel>,
    extensions: Extensions<JsonValue>,
}
impl ImsiTypeBuilder {
    pub fn imsi(mut self, value: ImsiModel) -> Self {
        self.imsi = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ImsiType> {
        Ok(ImsiType {
            imsi: self
                .imsi
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ImsiTypeBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ImsiTypeBuilder([REDACTED])")
    }
}
impl fmt::Debug for ImsiType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ImsiType([REDACTED])")
    }
}

/// Native typed union derived from pan-scm-sdk 0.15.1 (`scm.models.objects.external_dynamic_lists.IpModel.recurring`).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum IpModelRecurring {
    FiveMinuteRecurringModel(FiveMinuteRecurringModel),
    HourlyRecurringModel(HourlyRecurringModel),
    DailyRecurringModel(DailyRecurringModel),
    WeeklyRecurringModel(WeeklyRecurringModel),
    MonthlyRecurringModel(MonthlyRecurringModel),
    Unknown(JsonValue),
}
impl fmt::Debug for IpModelRecurring {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IpModelRecurring([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.external_dynamic_lists.IpModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IpModel {
    #[serde(rename = "auth", default)]
    pub auth: Patch<AuthModel>,
    #[serde(rename = "certificate_profile", default)]
    pub certificate_profile: Patch<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "exception_list", default)]
    pub exception_list: Patch<Vec<String>>,
    #[serde(rename = "recurring")]
    pub recurring: IpModelRecurring,
    #[serde(rename = "url", default)]
    pub url: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IpModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "auth",
            "certificate_profile",
            "description",
            "exception_list",
            "recurring",
            "url",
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
        if !self.auth.is_unset() {
            map.serialize_entry("auth", &self.auth)?;
        }
        if !self.certificate_profile.is_unset() {
            map.serialize_entry("certificate_profile", &self.certificate_profile)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.exception_list.is_unset() {
            map.serialize_entry("exception_list", &self.exception_list)?;
        }
        map.serialize_entry("recurring", &self.recurring)?;
        if !self.url.is_unset() {
            map.serialize_entry("url", &self.url)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IpModel {
    pub fn builder() -> IpModelBuilder {
        <IpModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct IpModelBuilder {
    auth: Patch<AuthModel>,
    certificate_profile: Patch<String>,
    description: Patch<String>,
    exception_list: Patch<Vec<String>>,
    recurring: Option<IpModelRecurring>,
    url: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl IpModelBuilder {
    pub fn auth(mut self, value: Patch<AuthModel>) -> Self {
        self.auth = value;
        self
    }
    pub fn certificate_profile(mut self, value: Patch<String>) -> Self {
        self.certificate_profile = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn exception_list(mut self, value: Patch<Vec<String>>) -> Self {
        self.exception_list = value;
        self
    }
    pub fn recurring(mut self, value: IpModelRecurring) -> Self {
        self.recurring = Some(value);
        self
    }
    pub fn url(mut self, value: Optional<String>) -> Self {
        self.url = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IpModel> {
        Ok(IpModel {
            auth: self.auth,
            certificate_profile: self.certificate_profile,
            description: self.description,
            exception_list: self.exception_list,
            recurring: self
                .recurring
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            url: self.url,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for IpModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IpModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for IpModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IpModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.external_dynamic_lists.IpType`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IpType {
    #[serde(rename = "ip")]
    pub ip: IpModel,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IpType {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["ip"];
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
        map.serialize_entry("ip", &self.ip)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IpType {
    pub fn builder() -> IpTypeBuilder {
        <IpTypeBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct IpTypeBuilder {
    ip: Option<IpModel>,
    extensions: Extensions<JsonValue>,
}
impl IpTypeBuilder {
    pub fn ip(mut self, value: IpModel) -> Self {
        self.ip = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IpType> {
        Ok(IpType {
            ip: self
                .ip
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for IpTypeBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IpTypeBuilder([REDACTED])")
    }
}
impl fmt::Debug for IpType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IpType([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.external_dynamic_lists.MonthlyRecurringModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct MonthlyRecurringModel {
    #[serde(rename = "monthly")]
    pub monthly: MonthlyModel,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for MonthlyRecurringModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["monthly"];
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
        map.serialize_entry("monthly", &self.monthly)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl MonthlyRecurringModel {
    pub fn builder() -> MonthlyRecurringModelBuilder {
        <MonthlyRecurringModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct MonthlyRecurringModelBuilder {
    monthly: Option<MonthlyModel>,
    extensions: Extensions<JsonValue>,
}
impl MonthlyRecurringModelBuilder {
    pub fn monthly(mut self, value: MonthlyModel) -> Self {
        self.monthly = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<MonthlyRecurringModel> {
        Ok(MonthlyRecurringModel {
            monthly: self
                .monthly
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for MonthlyRecurringModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MonthlyRecurringModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for MonthlyRecurringModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MonthlyRecurringModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.external_dynamic_lists.PredefinedIpModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PredefinedIpModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "exception_list", default)]
    pub exception_list: Patch<Vec<String>>,
    #[serde(rename = "url")]
    pub url: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PredefinedIpModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["description", "exception_list", "url"];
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
        if !self.exception_list.is_unset() {
            map.serialize_entry("exception_list", &self.exception_list)?;
        }
        map.serialize_entry("url", &self.url)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PredefinedIpModel {
    pub fn builder() -> PredefinedIpModelBuilder {
        <PredefinedIpModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct PredefinedIpModelBuilder {
    description: Patch<String>,
    exception_list: Patch<Vec<String>>,
    url: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl PredefinedIpModelBuilder {
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn exception_list(mut self, value: Patch<Vec<String>>) -> Self {
        self.exception_list = value;
        self
    }
    pub fn url(mut self, value: String) -> Self {
        self.url = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PredefinedIpModel> {
        Ok(PredefinedIpModel {
            description: self.description,
            exception_list: self.exception_list,
            url: self
                .url
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for PredefinedIpModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PredefinedIpModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for PredefinedIpModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PredefinedIpModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.external_dynamic_lists.PredefinedIpType`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PredefinedIpType {
    #[serde(rename = "predefined_ip")]
    pub predefined_ip: PredefinedIpModel,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PredefinedIpType {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["predefined_ip"];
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
        map.serialize_entry("predefined_ip", &self.predefined_ip)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PredefinedIpType {
    pub fn builder() -> PredefinedIpTypeBuilder {
        <PredefinedIpTypeBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct PredefinedIpTypeBuilder {
    predefined_ip: Option<PredefinedIpModel>,
    extensions: Extensions<JsonValue>,
}
impl PredefinedIpTypeBuilder {
    pub fn predefined_ip(mut self, value: PredefinedIpModel) -> Self {
        self.predefined_ip = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PredefinedIpType> {
        Ok(PredefinedIpType {
            predefined_ip: self
                .predefined_ip
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for PredefinedIpTypeBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PredefinedIpTypeBuilder([REDACTED])")
    }
}
impl fmt::Debug for PredefinedIpType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PredefinedIpType([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.external_dynamic_lists.PredefinedUrlModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PredefinedUrlModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "exception_list", default)]
    pub exception_list: Patch<Vec<String>>,
    #[serde(rename = "url")]
    pub url: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PredefinedUrlModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["description", "exception_list", "url"];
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
        if !self.exception_list.is_unset() {
            map.serialize_entry("exception_list", &self.exception_list)?;
        }
        map.serialize_entry("url", &self.url)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PredefinedUrlModel {
    pub fn builder() -> PredefinedUrlModelBuilder {
        <PredefinedUrlModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct PredefinedUrlModelBuilder {
    description: Patch<String>,
    exception_list: Patch<Vec<String>>,
    url: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl PredefinedUrlModelBuilder {
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn exception_list(mut self, value: Patch<Vec<String>>) -> Self {
        self.exception_list = value;
        self
    }
    pub fn url(mut self, value: String) -> Self {
        self.url = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PredefinedUrlModel> {
        Ok(PredefinedUrlModel {
            description: self.description,
            exception_list: self.exception_list,
            url: self
                .url
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for PredefinedUrlModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PredefinedUrlModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for PredefinedUrlModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PredefinedUrlModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.external_dynamic_lists.PredefinedUrlType`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PredefinedUrlType {
    #[serde(rename = "predefined_url")]
    pub predefined_url: PredefinedUrlModel,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PredefinedUrlType {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["predefined_url"];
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
        map.serialize_entry("predefined_url", &self.predefined_url)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PredefinedUrlType {
    pub fn builder() -> PredefinedUrlTypeBuilder {
        <PredefinedUrlTypeBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct PredefinedUrlTypeBuilder {
    predefined_url: Option<PredefinedUrlModel>,
    extensions: Extensions<JsonValue>,
}
impl PredefinedUrlTypeBuilder {
    pub fn predefined_url(mut self, value: PredefinedUrlModel) -> Self {
        self.predefined_url = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PredefinedUrlType> {
        Ok(PredefinedUrlType {
            predefined_url: self
                .predefined_url
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for PredefinedUrlTypeBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PredefinedUrlTypeBuilder([REDACTED])")
    }
}
impl fmt::Debug for PredefinedUrlType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PredefinedUrlType([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.external_dynamic_lists.UrlType`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct UrlType {
    #[serde(rename = "url")]
    pub url: UrlTypeModel,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for UrlType {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["url"];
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
        map.serialize_entry("url", &self.url)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl UrlType {
    pub fn builder() -> UrlTypeBuilder {
        <UrlTypeBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct UrlTypeBuilder {
    url: Option<UrlTypeModel>,
    extensions: Extensions<JsonValue>,
}
impl UrlTypeBuilder {
    pub fn url(mut self, value: UrlTypeModel) -> Self {
        self.url = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<UrlType> {
        Ok(UrlType {
            url: self
                .url
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for UrlTypeBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UrlTypeBuilder([REDACTED])")
    }
}
impl fmt::Debug for UrlType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UrlType([REDACTED])")
    }
}

/// Native typed union derived from pan-scm-sdk 0.15.1 (`scm.models.objects.external_dynamic_lists.UrlTypeModel.recurring`).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum UrlTypeModelRecurring {
    FiveMinuteRecurringModel(FiveMinuteRecurringModel),
    HourlyRecurringModel(HourlyRecurringModel),
    DailyRecurringModel(DailyRecurringModel),
    WeeklyRecurringModel(WeeklyRecurringModel),
    MonthlyRecurringModel(MonthlyRecurringModel),
    Unknown(JsonValue),
}
impl fmt::Debug for UrlTypeModelRecurring {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UrlTypeModelRecurring([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.external_dynamic_lists.UrlTypeModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct UrlTypeModel {
    #[serde(rename = "auth", default)]
    pub auth: Patch<AuthModel>,
    #[serde(rename = "certificate_profile", default)]
    pub certificate_profile: Patch<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "exception_list", default)]
    pub exception_list: Patch<Vec<String>>,
    #[serde(rename = "recurring")]
    pub recurring: UrlTypeModelRecurring,
    #[serde(rename = "url", default)]
    pub url: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for UrlTypeModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "auth",
            "certificate_profile",
            "description",
            "exception_list",
            "recurring",
            "url",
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
        if !self.auth.is_unset() {
            map.serialize_entry("auth", &self.auth)?;
        }
        if !self.certificate_profile.is_unset() {
            map.serialize_entry("certificate_profile", &self.certificate_profile)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.exception_list.is_unset() {
            map.serialize_entry("exception_list", &self.exception_list)?;
        }
        map.serialize_entry("recurring", &self.recurring)?;
        if !self.url.is_unset() {
            map.serialize_entry("url", &self.url)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl UrlTypeModel {
    pub fn builder() -> UrlTypeModelBuilder {
        <UrlTypeModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct UrlTypeModelBuilder {
    auth: Patch<AuthModel>,
    certificate_profile: Patch<String>,
    description: Patch<String>,
    exception_list: Patch<Vec<String>>,
    recurring: Option<UrlTypeModelRecurring>,
    url: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl UrlTypeModelBuilder {
    pub fn auth(mut self, value: Patch<AuthModel>) -> Self {
        self.auth = value;
        self
    }
    pub fn certificate_profile(mut self, value: Patch<String>) -> Self {
        self.certificate_profile = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn exception_list(mut self, value: Patch<Vec<String>>) -> Self {
        self.exception_list = value;
        self
    }
    pub fn recurring(mut self, value: UrlTypeModelRecurring) -> Self {
        self.recurring = Some(value);
        self
    }
    pub fn url(mut self, value: Optional<String>) -> Self {
        self.url = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<UrlTypeModel> {
        Ok(UrlTypeModel {
            auth: self.auth,
            certificate_profile: self.certificate_profile,
            description: self.description,
            exception_list: self.exception_list,
            recurring: self
                .recurring
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            url: self.url,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for UrlTypeModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UrlTypeModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for UrlTypeModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UrlTypeModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.external_dynamic_lists.WeeklyRecurringModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct WeeklyRecurringModel {
    #[serde(rename = "weekly")]
    pub weekly: WeeklyModel,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for WeeklyRecurringModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["weekly"];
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
        map.serialize_entry("weekly", &self.weekly)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl WeeklyRecurringModel {
    pub fn builder() -> WeeklyRecurringModelBuilder {
        <WeeklyRecurringModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct WeeklyRecurringModelBuilder {
    weekly: Option<WeeklyModel>,
    extensions: Extensions<JsonValue>,
}
impl WeeklyRecurringModelBuilder {
    pub fn weekly(mut self, value: WeeklyModel) -> Self {
        self.weekly = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<WeeklyRecurringModel> {
        Ok(WeeklyRecurringModel {
            weekly: self
                .weekly
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for WeeklyRecurringModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WeeklyRecurringModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for WeeklyRecurringModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WeeklyRecurringModel([REDACTED])")
    }
}
