//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.insights.alerts`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.insights.alerts.Alert`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct Alert {
    #[serde(rename = "age", default)]
    pub age: Patch<i64>,
    #[serde(rename = "alert_id", default)]
    pub alert_id: Optional<String>,
    #[serde(rename = "category", default)]
    pub category: Patch<String>,
    #[serde(rename = "clear_reason", default)]
    pub clear_reason: Patch<String>,
    #[serde(rename = "code", default)]
    pub code: Patch<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "message", default)]
    pub message: Patch<String>,
    #[serde(rename = "primary_impacted_objects", default)]
    pub primary_impacted_objects: Patch<Vec<String>>,
    #[serde(rename = "raised_time", default)]
    pub raised_time: Patch<String>,
    #[serde(rename = "resource_context", default)]
    pub resource_context: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "severity", default)]
    pub severity: Patch<String>,
    #[serde(rename = "severity_id", default)]
    pub severity_id: Patch<i64>,
    #[serde(rename = "source", default)]
    pub source: Patch<String>,
    #[serde(rename = "state", default)]
    pub state: Patch<String>,
    #[serde(rename = "updated_time", default)]
    pub updated_time: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for Alert {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "age",
            "alert_id",
            "category",
            "clear_reason",
            "code",
            "description",
            "folder",
            "message",
            "primary_impacted_objects",
            "raised_time",
            "resource_context",
            "severity",
            "severity_id",
            "source",
            "state",
            "updated_time",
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
        if !self.age.is_unset() {
            map.serialize_entry("age", &self.age)?;
        }
        if !self.alert_id.is_unset() {
            map.serialize_entry("alert_id", &self.alert_id)?;
        }
        if !self.category.is_unset() {
            map.serialize_entry("category", &self.category)?;
        }
        if !self.clear_reason.is_unset() {
            map.serialize_entry("clear_reason", &self.clear_reason)?;
        }
        if !self.code.is_unset() {
            map.serialize_entry("code", &self.code)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.message.is_unset() {
            map.serialize_entry("message", &self.message)?;
        }
        if !self.primary_impacted_objects.is_unset() {
            map.serialize_entry("primary_impacted_objects", &self.primary_impacted_objects)?;
        }
        if !self.raised_time.is_unset() {
            map.serialize_entry("raised_time", &self.raised_time)?;
        }
        if !self.resource_context.is_unset() {
            map.serialize_entry("resource_context", &self.resource_context)?;
        }
        if !self.severity.is_unset() {
            map.serialize_entry("severity", &self.severity)?;
        }
        if !self.severity_id.is_unset() {
            map.serialize_entry("severity_id", &self.severity_id)?;
        }
        if !self.source.is_unset() {
            map.serialize_entry("source", &self.source)?;
        }
        if !self.state.is_unset() {
            map.serialize_entry("state", &self.state)?;
        }
        if !self.updated_time.is_unset() {
            map.serialize_entry("updated_time", &self.updated_time)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl Alert {
    pub fn builder() -> AlertBuilder {
        <AlertBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AlertBuilder {
    age: Patch<i64>,
    alert_id: Optional<String>,
    category: Patch<String>,
    clear_reason: Patch<String>,
    code: Patch<String>,
    description: Patch<String>,
    folder: Patch<String>,
    message: Patch<String>,
    primary_impacted_objects: Patch<Vec<String>>,
    raised_time: Patch<String>,
    resource_context: Patch<TypedMap<JsonValue>>,
    severity: Patch<String>,
    severity_id: Patch<i64>,
    source: Patch<String>,
    state: Patch<String>,
    updated_time: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl AlertBuilder {
    pub fn age(mut self, value: Patch<i64>) -> Self {
        self.age = value;
        self
    }
    pub fn alert_id(mut self, value: Optional<String>) -> Self {
        self.alert_id = value;
        self
    }
    pub fn category(mut self, value: Patch<String>) -> Self {
        self.category = value;
        self
    }
    pub fn clear_reason(mut self, value: Patch<String>) -> Self {
        self.clear_reason = value;
        self
    }
    pub fn code(mut self, value: Patch<String>) -> Self {
        self.code = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn message(mut self, value: Patch<String>) -> Self {
        self.message = value;
        self
    }
    pub fn primary_impacted_objects(mut self, value: Patch<Vec<String>>) -> Self {
        self.primary_impacted_objects = value;
        self
    }
    pub fn raised_time(mut self, value: Patch<String>) -> Self {
        self.raised_time = value;
        self
    }
    pub fn resource_context(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.resource_context = value;
        self
    }
    pub fn severity(mut self, value: Patch<String>) -> Self {
        self.severity = value;
        self
    }
    pub fn severity_id(mut self, value: Patch<i64>) -> Self {
        self.severity_id = value;
        self
    }
    pub fn source(mut self, value: Patch<String>) -> Self {
        self.source = value;
        self
    }
    pub fn state(mut self, value: Patch<String>) -> Self {
        self.state = value;
        self
    }
    pub fn updated_time(mut self, value: Patch<String>) -> Self {
        self.updated_time = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<Alert> {
        Ok(Alert {
            age: self.age,
            alert_id: self.alert_id,
            category: self.category,
            clear_reason: self.clear_reason,
            code: self.code,
            description: self.description,
            folder: self.folder,
            message: self.message,
            primary_impacted_objects: self.primary_impacted_objects,
            raised_time: self.raised_time,
            resource_context: self.resource_context,
            severity: self.severity,
            severity_id: self.severity_id,
            source: self.source,
            state: self.state,
            updated_time: self.updated_time,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AlertBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AlertBuilder([REDACTED])")
    }
}
impl fmt::Debug for Alert {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Alert([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.insights.alerts.AlertFilter`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AlertFilter {
    #[serde(rename = "category", default)]
    pub category: Patch<String>,
    #[serde(rename = "end_time", default)]
    pub end_time: Patch<i64>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "max_results", default)]
    pub max_results: Patch<i64>,
    #[serde(rename = "severity", default)]
    pub severity: Patch<Vec<String>>,
    #[serde(rename = "start_time", default)]
    pub start_time: Patch<i64>,
    #[serde(rename = "status", default)]
    pub status: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AlertFilter {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "category",
            "end_time",
            "folder",
            "max_results",
            "severity",
            "start_time",
            "status",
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
        if !self.category.is_unset() {
            map.serialize_entry("category", &self.category)?;
        }
        if !self.end_time.is_unset() {
            map.serialize_entry("end_time", &self.end_time)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.max_results.is_unset() {
            map.serialize_entry("max_results", &self.max_results)?;
        }
        if !self.severity.is_unset() {
            map.serialize_entry("severity", &self.severity)?;
        }
        if !self.start_time.is_unset() {
            map.serialize_entry("start_time", &self.start_time)?;
        }
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AlertFilter {
    pub fn builder() -> AlertFilterBuilder {
        <AlertFilterBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AlertFilterBuilder {
    category: Patch<String>,
    end_time: Patch<i64>,
    folder: Patch<String>,
    max_results: Patch<i64>,
    severity: Patch<Vec<String>>,
    start_time: Patch<i64>,
    status: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl AlertFilterBuilder {
    pub fn category(mut self, value: Patch<String>) -> Self {
        self.category = value;
        self
    }
    pub fn end_time(mut self, value: Patch<i64>) -> Self {
        self.end_time = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn max_results(mut self, value: Patch<i64>) -> Self {
        self.max_results = value;
        self
    }
    pub fn severity(mut self, value: Patch<Vec<String>>) -> Self {
        self.severity = value;
        self
    }
    pub fn start_time(mut self, value: Patch<i64>) -> Self {
        self.start_time = value;
        self
    }
    pub fn status(mut self, value: Patch<Vec<String>>) -> Self {
        self.status = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AlertFilter> {
        Ok(AlertFilter {
            category: self.category,
            end_time: self.end_time,
            folder: self.folder,
            max_results: self.max_results,
            severity: self.severity,
            start_time: self.start_time,
            status: self.status,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AlertFilterBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AlertFilterBuilder([REDACTED])")
    }
}
impl fmt::Debug for AlertFilter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AlertFilter([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.insights.alerts.AlertQuery`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AlertQuery {
    #[serde(rename = "count", default)]
    pub count: Patch<i64>,
    #[serde(rename = "filter", default)]
    pub filter: Patch<AlertQueryFilter>,
    #[serde(rename = "histogram", default)]
    pub histogram: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "properties", default)]
    pub properties: Patch<Vec<AlertQueryProperty>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AlertQuery {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["count", "filter", "histogram", "properties"];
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
        if !self.count.is_unset() {
            map.serialize_entry("count", &self.count)?;
        }
        if !self.filter.is_unset() {
            map.serialize_entry("filter", &self.filter)?;
        }
        if !self.histogram.is_unset() {
            map.serialize_entry("histogram", &self.histogram)?;
        }
        if !self.properties.is_unset() {
            map.serialize_entry("properties", &self.properties)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AlertQuery {
    pub fn builder() -> AlertQueryBuilder {
        <AlertQueryBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AlertQueryBuilder {
    count: Patch<i64>,
    filter: Patch<AlertQueryFilter>,
    histogram: Patch<TypedMap<JsonValue>>,
    properties: Patch<Vec<AlertQueryProperty>>,
    extensions: Extensions<JsonValue>,
}
impl AlertQueryBuilder {
    pub fn count(mut self, value: Patch<i64>) -> Self {
        self.count = value;
        self
    }
    pub fn filter(mut self, value: Patch<AlertQueryFilter>) -> Self {
        self.filter = value;
        self
    }
    pub fn histogram(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.histogram = value;
        self
    }
    pub fn properties(mut self, value: Patch<Vec<AlertQueryProperty>>) -> Self {
        self.properties = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AlertQuery> {
        Ok(AlertQuery {
            count: self.count,
            filter: self.filter,
            histogram: self.histogram,
            properties: self.properties,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AlertQueryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AlertQueryBuilder([REDACTED])")
    }
}
impl fmt::Debug for AlertQuery {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AlertQuery([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.insights.alerts.AlertQueryFilter`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AlertQueryFilter {
    #[serde(rename = "operator", default)]
    pub operator: Patch<String>,
    #[serde(rename = "rules")]
    pub rules: Vec<TypedMap<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AlertQueryFilter {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["operator", "rules"];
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
        if !self.operator.is_unset() {
            map.serialize_entry("operator", &self.operator)?;
        }
        map.serialize_entry("rules", &self.rules)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AlertQueryFilter {
    pub fn builder() -> AlertQueryFilterBuilder {
        <AlertQueryFilterBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AlertQueryFilterBuilder {
    operator: Patch<String>,
    rules: Option<Vec<TypedMap<JsonValue>>>,
    extensions: Extensions<JsonValue>,
}
impl AlertQueryFilterBuilder {
    pub fn operator(mut self, value: Patch<String>) -> Self {
        self.operator = value;
        self
    }
    pub fn rules(mut self, value: Vec<TypedMap<JsonValue>>) -> Self {
        self.rules = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AlertQueryFilter> {
        Ok(AlertQueryFilter {
            operator: self.operator,
            rules: self
                .rules
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AlertQueryFilterBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AlertQueryFilterBuilder([REDACTED])")
    }
}
impl fmt::Debug for AlertQueryFilter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AlertQueryFilter([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.insights.alerts.AlertQueryProperty`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AlertQueryProperty {
    #[serde(rename = "alias", default)]
    pub alias: Patch<String>,
    #[serde(rename = "function", default)]
    pub function: Patch<String>,
    #[serde(rename = "property")]
    pub property: String,
    #[serde(rename = "sort", default)]
    pub sort: Patch<TypedMap<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AlertQueryProperty {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["alias", "function", "property", "sort"];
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
        if !self.alias.is_unset() {
            map.serialize_entry("alias", &self.alias)?;
        }
        if !self.function.is_unset() {
            map.serialize_entry("function", &self.function)?;
        }
        map.serialize_entry("property", &self.property)?;
        if !self.sort.is_unset() {
            map.serialize_entry("sort", &self.sort)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AlertQueryProperty {
    pub fn builder() -> AlertQueryPropertyBuilder {
        <AlertQueryPropertyBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AlertQueryPropertyBuilder {
    alias: Patch<String>,
    function: Patch<String>,
    property: Option<String>,
    sort: Patch<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl AlertQueryPropertyBuilder {
    pub fn alias(mut self, value: Patch<String>) -> Self {
        self.alias = value;
        self
    }
    pub fn function(mut self, value: Patch<String>) -> Self {
        self.function = value;
        self
    }
    pub fn property(mut self, value: String) -> Self {
        self.property = Some(value);
        self
    }
    pub fn sort(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.sort = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AlertQueryProperty> {
        Ok(AlertQueryProperty {
            alias: self.alias,
            function: self.function,
            property: self
                .property
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            sort: self.sort,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AlertQueryPropertyBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AlertQueryPropertyBuilder([REDACTED])")
    }
}
impl fmt::Debug for AlertQueryProperty {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AlertQueryProperty([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.insights.alerts.AlertStatistic`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AlertStatistic {
    #[serde(rename = "category", default)]
    pub category: Patch<String>,
    #[serde(rename = "count", default)]
    pub count: Patch<i64>,
    #[serde(rename = "severity", default)]
    pub severity: Patch<String>,
    #[serde(rename = "severity_id", default)]
    pub severity_id: Patch<i64>,
    #[serde(rename = "state", default)]
    pub state: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AlertStatistic {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["category", "count", "severity", "severity_id", "state"];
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
        if !self.category.is_unset() {
            map.serialize_entry("category", &self.category)?;
        }
        if !self.count.is_unset() {
            map.serialize_entry("count", &self.count)?;
        }
        if !self.severity.is_unset() {
            map.serialize_entry("severity", &self.severity)?;
        }
        if !self.severity_id.is_unset() {
            map.serialize_entry("severity_id", &self.severity_id)?;
        }
        if !self.state.is_unset() {
            map.serialize_entry("state", &self.state)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AlertStatistic {
    pub fn builder() -> AlertStatisticBuilder {
        <AlertStatisticBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AlertStatisticBuilder {
    category: Patch<String>,
    count: Patch<i64>,
    severity: Patch<String>,
    severity_id: Patch<i64>,
    state: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl AlertStatisticBuilder {
    pub fn category(mut self, value: Patch<String>) -> Self {
        self.category = value;
        self
    }
    pub fn count(mut self, value: Patch<i64>) -> Self {
        self.count = value;
        self
    }
    pub fn severity(mut self, value: Patch<String>) -> Self {
        self.severity = value;
        self
    }
    pub fn severity_id(mut self, value: Patch<i64>) -> Self {
        self.severity_id = value;
        self
    }
    pub fn state(mut self, value: Patch<String>) -> Self {
        self.state = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AlertStatistic> {
        Ok(AlertStatistic {
            category: self.category,
            count: self.count,
            severity: self.severity,
            severity_id: self.severity_id,
            state: self.state,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AlertStatisticBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AlertStatisticBuilder([REDACTED])")
    }
}
impl fmt::Debug for AlertStatistic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AlertStatistic([REDACTED])")
    }
}
