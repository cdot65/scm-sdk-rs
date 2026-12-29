//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.insights.common`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.insights.common.InsightsResponse`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct InsightsResponse {
    #[serde(rename = "data")]
    pub data: Vec<TypedMap<JsonValue>>,
    #[serde(rename = "header")]
    pub header: InsightsResponseHeader,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for InsightsResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["data", "header"];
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
        map.serialize_entry("data", &self.data)?;
        map.serialize_entry("header", &self.header)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl InsightsResponse {
    pub fn builder() -> InsightsResponseBuilder {
        <InsightsResponseBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct InsightsResponseBuilder {
    data: Option<Vec<TypedMap<JsonValue>>>,
    header: Option<InsightsResponseHeader>,
    extensions: Extensions<JsonValue>,
}
impl InsightsResponseBuilder {
    pub fn data(mut self, value: Vec<TypedMap<JsonValue>>) -> Self {
        self.data = Some(value);
        self
    }
    pub fn header(mut self, value: InsightsResponseHeader) -> Self {
        self.header = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<InsightsResponse> {
        Ok(InsightsResponse {
            data: self
                .data
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            header: self
                .header
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for InsightsResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InsightsResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for InsightsResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InsightsResponse([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.insights.common.InsightsResponseHeader`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct InsightsResponseHeader {
    #[serde(rename = "cache_operation", default)]
    pub cache_operation: Patch<String>,
    #[serde(rename = "createdAt")]
    pub created_at: String,
    #[serde(rename = "dataCount")]
    pub data_count: i64,
    #[serde(rename = "fieldList")]
    pub field_list: Vec<TypedMap<JsonValue>>,
    #[serde(rename = "isResourceDataOverridden")]
    pub is_resource_data_overridden: bool,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "queryInput", default)]
    pub query_input: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "requestId")]
    pub request_id: String,
    #[serde(rename = "status")]
    pub status: TypedMap<JsonValue>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for InsightsResponseHeader {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "cache_operation",
            "createdAt",
            "dataCount",
            "fieldList",
            "isResourceDataOverridden",
            "name",
            "queryInput",
            "requestId",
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
        if !self.cache_operation.is_unset() {
            map.serialize_entry("cache_operation", &self.cache_operation)?;
        }
        map.serialize_entry("createdAt", &self.created_at)?;
        map.serialize_entry("dataCount", &self.data_count)?;
        map.serialize_entry("fieldList", &self.field_list)?;
        map.serialize_entry(
            "isResourceDataOverridden",
            &self.is_resource_data_overridden,
        )?;
        map.serialize_entry("name", &self.name)?;
        if !self.query_input.is_unset() {
            map.serialize_entry("queryInput", &self.query_input)?;
        }
        map.serialize_entry("requestId", &self.request_id)?;
        map.serialize_entry("status", &self.status)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl InsightsResponseHeader {
    pub fn builder() -> InsightsResponseHeaderBuilder {
        <InsightsResponseHeaderBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct InsightsResponseHeaderBuilder {
    cache_operation: Patch<String>,
    created_at: Option<String>,
    data_count: Option<i64>,
    field_list: Option<Vec<TypedMap<JsonValue>>>,
    is_resource_data_overridden: Option<bool>,
    name: Option<String>,
    query_input: Patch<TypedMap<JsonValue>>,
    request_id: Option<String>,
    status: Option<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl InsightsResponseHeaderBuilder {
    pub fn cache_operation(mut self, value: Patch<String>) -> Self {
        self.cache_operation = value;
        self
    }
    pub fn created_at(mut self, value: String) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn data_count(mut self, value: i64) -> Self {
        self.data_count = Some(value);
        self
    }
    pub fn field_list(mut self, value: Vec<TypedMap<JsonValue>>) -> Self {
        self.field_list = Some(value);
        self
    }
    pub fn is_resource_data_overridden(mut self, value: bool) -> Self {
        self.is_resource_data_overridden = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn query_input(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.query_input = value;
        self
    }
    pub fn request_id(mut self, value: String) -> Self {
        self.request_id = Some(value);
        self
    }
    pub fn status(mut self, value: TypedMap<JsonValue>) -> Self {
        self.status = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<InsightsResponseHeader> {
        Ok(InsightsResponseHeader {
            cache_operation: self.cache_operation,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            data_count: self
                .data_count
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            field_list: self
                .field_list
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            is_resource_data_overridden: self
                .is_resource_data_overridden
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            query_input: self.query_input,
            request_id: self
                .request_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for InsightsResponseHeaderBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InsightsResponseHeaderBuilder([REDACTED])")
    }
}
impl fmt::Debug for InsightsResponseHeader {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InsightsResponseHeader([REDACTED])")
    }
}
