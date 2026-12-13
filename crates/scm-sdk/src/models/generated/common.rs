//! Generated native models. Regenerate with tools/generate_models.py.
#![allow(clippy::large_enum_variant)]
#![allow(unused_imports)]
use super::support::*;
use super::*;
use crate::data::{FiniteNumber, JsonObject, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Action {
    Allow,
    Block,
    Alert,
    Unknown(String),
}
impl Action {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Allow => "allow",
            Self::Block => "block",
            Self::Alert => "alert",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for Action {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for Action {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "allow" => Self::Allow,
            "block" => Self::Block,
            "alert" => Self::Alert,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for Action {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Action([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Category {
    Benign,
    Malicious,
    UnknownValue,
    Unknown(String),
}
impl Category {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Benign => "benign",
            Self::Malicious => "malicious",
            Self::UnknownValue => "unknown",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for Category {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for Category {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "benign" => Self::Benign,
            "malicious" => Self::Malicious,
            "unknown" => Self::UnknownValue,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for Category {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Category([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008731`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ErrorResponse {
    #[serde(rename = "status_code", default)]
    pub status_code: Optional<FiniteNumber>,
    #[serde(rename = "message", default)]
    pub message: Optional<String>,
    #[serde(rename = "error", default)]
    pub error: Optional<ErrorResponseError>,
    #[serde(rename = "retry_after", default)]
    pub retry_after: Optional<ErrorResponseRetryAfter>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ErrorResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["status_code", "message", "error", "retry_after"];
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
        if !self.status_code.is_unset() {
            map.serialize_entry("status_code", &self.status_code)?;
        }
        if !self.message.is_unset() {
            map.serialize_entry("message", &self.message)?;
        }
        if !self.error.is_unset() {
            map.serialize_entry("error", &self.error)?;
        }
        if !self.retry_after.is_unset() {
            map.serialize_entry("retry_after", &self.retry_after)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ErrorResponse {
    pub fn builder() -> ErrorResponseBuilder {
        ErrorResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008731";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ErrorResponseBuilder {
    status_code: Optional<FiniteNumber>,
    message: Optional<String>,
    error: Optional<ErrorResponseError>,
    retry_after: Optional<ErrorResponseRetryAfter>,
    extensions: Extensions<JsonValue>,
}
impl ErrorResponseBuilder {
    pub fn status_code(mut self, value: Optional<FiniteNumber>) -> Self {
        self.status_code = value;
        self
    }
    pub fn message(mut self, value: Optional<String>) -> Self {
        self.message = value;
        self
    }
    pub fn error(mut self, value: Optional<ErrorResponseError>) -> Self {
        self.error = value;
        self
    }
    pub fn retry_after(mut self, value: Optional<ErrorResponseRetryAfter>) -> Self {
        self.retry_after = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ErrorResponse> {
        Ok(ErrorResponse {
            status_code: self.status_code,
            message: self.message,
            error: self.error,
            retry_after: self.retry_after,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ErrorResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ErrorResponse::parse(value, mode)
    }
}
impl fmt::Debug for ErrorResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ErrorResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ErrorResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ErrorResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008738`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ErrorResponseError {
    #[serde(rename = "message", default)]
    pub message: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ErrorResponseError {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["message"];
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
        if !self.message.is_unset() {
            map.serialize_entry("message", &self.message)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ErrorResponseError {
    pub fn builder() -> ErrorResponseErrorBuilder {
        ErrorResponseErrorBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008738";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ErrorResponseErrorBuilder {
    message: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl ErrorResponseErrorBuilder {
    pub fn message(mut self, value: Optional<String>) -> Self {
        self.message = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ErrorResponseError> {
        Ok(ErrorResponseError {
            message: self.message,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ErrorResponseError> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ErrorResponseError::parse(value, mode)
    }
}
impl fmt::Debug for ErrorResponseErrorBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ErrorResponseErrorBuilder([REDACTED])")
    }
}
impl fmt::Debug for ErrorResponseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ErrorResponseError([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008743`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ErrorResponseRetryAfter {
    #[serde(rename = "interval", default)]
    pub interval: Optional<FiniteNumber>,
    #[serde(rename = "unit", default)]
    pub unit: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ErrorResponseRetryAfter {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["interval", "unit"];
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
        if !self.interval.is_unset() {
            map.serialize_entry("interval", &self.interval)?;
        }
        if !self.unit.is_unset() {
            map.serialize_entry("unit", &self.unit)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ErrorResponseRetryAfter {
    pub fn builder() -> ErrorResponseRetryAfterBuilder {
        ErrorResponseRetryAfterBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008743";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ErrorResponseRetryAfterBuilder {
    interval: Optional<FiniteNumber>,
    unit: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl ErrorResponseRetryAfterBuilder {
    pub fn interval(mut self, value: Optional<FiniteNumber>) -> Self {
        self.interval = value;
        self
    }
    pub fn unit(mut self, value: Optional<String>) -> Self {
        self.unit = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ErrorResponseRetryAfter> {
        Ok(ErrorResponseRetryAfter {
            interval: self.interval,
            unit: self.unit,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ErrorResponseRetryAfter> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ErrorResponseRetryAfter::parse(value, mode)
    }
}
impl fmt::Debug for ErrorResponseRetryAfterBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ErrorResponseRetryAfterBuilder([REDACTED])")
    }
}
impl fmt::Debug for ErrorResponseRetryAfter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ErrorResponseRetryAfter([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ErrorStatus {
    Error,
    Timeout,
    Unknown(String),
}
impl ErrorStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Error => "error",
            Self::Timeout => "timeout",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for ErrorStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ErrorStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "error" => Self::Error,
            "timeout" => Self::Timeout,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ErrorStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ErrorStatus([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Verdict {
    Benign,
    Malicious,
    UnknownValue,
    Unknown(String),
}
impl Verdict {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Benign => "benign",
            Self::Malicious => "malicious",
            Self::UnknownValue => "unknown",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for Verdict {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for Verdict {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "benign" => Self::Benign,
            "malicious" => Self::Malicious,
            "unknown" => Self::UnknownValue,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for Verdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Verdict([REDACTED])")
    }
}

/// Capability-preserving alias of the canonical native model.
pub type ActionType = Action;

/// Capability-preserving alias of the canonical native model.
pub type CategoryType = Category;

/// Capability-preserving alias of the canonical native model.
pub type ErrorStatusType = ErrorStatus;

/// Capability-preserving alias of the canonical native model.
pub type VerdictType = Verdict;

#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct Page<T> {
    pub content: Vec<T>,
    #[serde(rename = "empty", default)]
    pub empty: Optional<bool>,
    #[serde(rename = "first", default)]
    pub first: Optional<bool>,
    #[serde(rename = "last", default)]
    pub last: Optional<bool>,
    #[serde(rename = "number", default)]
    pub number: Optional<FiniteNumber>,
    #[serde(rename = "numberOfElements", default)]
    pub number_of_elements: Optional<FiniteNumber>,
    #[serde(rename = "pageable", default)]
    pub pageable: Optional<PageableObject>,
    #[serde(rename = "size", default)]
    pub size: Optional<FiniteNumber>,
    #[serde(rename = "sort", default)]
    pub sort: Optional<SortObject>,
    #[serde(rename = "totalElements", default)]
    pub total_elements: Optional<FiniteNumber>,
    #[serde(rename = "totalPages", default)]
    pub total_pages: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl<T> Page<T> {
    pub fn new(content: Vec<T>) -> Self {
        Self {
            content,
            empty: Optional::Unset,
            first: Optional::Unset,
            last: Optional::Unset,
            number: Optional::Unset,
            number_of_elements: Optional::Unset,
            pageable: Optional::Unset,
            size: Optional::Unset,
            sort: Optional::Unset,
            total_elements: Optional::Unset,
            total_pages: Optional::Unset,
            extensions: Extensions::default(),
        }
    }
}
impl<T: Serialize> Serialize for Page<T> {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "content",
            "empty",
            "first",
            "last",
            "number",
            "numberOfElements",
            "pageable",
            "size",
            "sort",
            "totalElements",
            "totalPages",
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
        let mut map = s.serialize_map(None)?;
        map.serialize_entry("content", &self.content)?;
        if !self.empty.is_unset() {
            map.serialize_entry("empty", &self.empty)?;
        }
        if !self.first.is_unset() {
            map.serialize_entry("first", &self.first)?;
        }
        if !self.last.is_unset() {
            map.serialize_entry("last", &self.last)?;
        }
        if !self.number.is_unset() {
            map.serialize_entry("number", &self.number)?;
        }
        if !self.number_of_elements.is_unset() {
            map.serialize_entry("numberOfElements", &self.number_of_elements)?;
        }
        if !self.pageable.is_unset() {
            map.serialize_entry("pageable", &self.pageable)?;
        }
        if !self.size.is_unset() {
            map.serialize_entry("size", &self.size)?;
        }
        if !self.sort.is_unset() {
            map.serialize_entry("sort", &self.sort)?;
        }
        if !self.total_elements.is_unset() {
            map.serialize_entry("totalElements", &self.total_elements)?;
        }
        if !self.total_pages.is_unset() {
            map.serialize_entry("totalPages", &self.total_pages)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl<T> fmt::Debug for Page<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Page([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008277`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PageableObject {
    #[serde(rename = "offset", default)]
    pub offset: Optional<FiniteNumber>,
    #[serde(rename = "pageNumber", default)]
    pub page_number: Optional<FiniteNumber>,
    #[serde(rename = "pageSize", default)]
    pub page_size: Optional<FiniteNumber>,
    #[serde(rename = "paged", default)]
    pub paged: Optional<bool>,
    #[serde(rename = "unpaged", default)]
    pub unpaged: Optional<bool>,
    #[serde(rename = "sort", default)]
    pub sort: Optional<SortObject>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PageableObject {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "offset",
            "pageNumber",
            "pageSize",
            "paged",
            "unpaged",
            "sort",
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
        if !self.offset.is_unset() {
            map.serialize_entry("offset", &self.offset)?;
        }
        if !self.page_number.is_unset() {
            map.serialize_entry("pageNumber", &self.page_number)?;
        }
        if !self.page_size.is_unset() {
            map.serialize_entry("pageSize", &self.page_size)?;
        }
        if !self.paged.is_unset() {
            map.serialize_entry("paged", &self.paged)?;
        }
        if !self.unpaged.is_unset() {
            map.serialize_entry("unpaged", &self.unpaged)?;
        }
        if !self.sort.is_unset() {
            map.serialize_entry("sort", &self.sort)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PageableObject {
    pub fn builder() -> PageableObjectBuilder {
        PageableObjectBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008277";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PageableObjectBuilder {
    offset: Optional<FiniteNumber>,
    page_number: Optional<FiniteNumber>,
    page_size: Optional<FiniteNumber>,
    paged: Optional<bool>,
    unpaged: Optional<bool>,
    sort: Optional<SortObject>,
    extensions: Extensions<JsonValue>,
}
impl PageableObjectBuilder {
    pub fn offset(mut self, value: Optional<FiniteNumber>) -> Self {
        self.offset = value;
        self
    }
    pub fn page_number(mut self, value: Optional<FiniteNumber>) -> Self {
        self.page_number = value;
        self
    }
    pub fn page_size(mut self, value: Optional<FiniteNumber>) -> Self {
        self.page_size = value;
        self
    }
    pub fn paged(mut self, value: Optional<bool>) -> Self {
        self.paged = value;
        self
    }
    pub fn unpaged(mut self, value: Optional<bool>) -> Self {
        self.unpaged = value;
        self
    }
    pub fn sort(mut self, value: Optional<SortObject>) -> Self {
        self.sort = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PageableObject> {
        Ok(PageableObject {
            offset: self.offset,
            page_number: self.page_number,
            page_size: self.page_size,
            paged: self.paged,
            unpaged: self.unpaged,
            sort: self.sort,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<PageableObject> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        PageableObject::parse(value, mode)
    }
}
impl fmt::Debug for PageableObjectBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PageableObjectBuilder([REDACTED])")
    }
}
impl fmt::Debug for PageableObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PageableObject([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008290`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SortObject {
    #[serde(rename = "empty", default)]
    pub empty: Optional<bool>,
    #[serde(rename = "sorted", default)]
    pub sorted: Optional<bool>,
    #[serde(rename = "unsorted", default)]
    pub unsorted: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SortObject {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["empty", "sorted", "unsorted"];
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
        if !self.empty.is_unset() {
            map.serialize_entry("empty", &self.empty)?;
        }
        if !self.sorted.is_unset() {
            map.serialize_entry("sorted", &self.sorted)?;
        }
        if !self.unsorted.is_unset() {
            map.serialize_entry("unsorted", &self.unsorted)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SortObject {
    pub fn builder() -> SortObjectBuilder {
        SortObjectBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008290";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct SortObjectBuilder {
    empty: Optional<bool>,
    sorted: Optional<bool>,
    unsorted: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl SortObjectBuilder {
    pub fn empty(mut self, value: Optional<bool>) -> Self {
        self.empty = value;
        self
    }
    pub fn sorted(mut self, value: Optional<bool>) -> Self {
        self.sorted = value;
        self
    }
    pub fn unsorted(mut self, value: Optional<bool>) -> Self {
        self.unsorted = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SortObject> {
        Ok(SortObject {
            empty: self.empty,
            sorted: self.sorted,
            unsorted: self.unsorted,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<SortObject> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        SortObject::parse(value, mode)
    }
}
impl fmt::Debug for SortObjectBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SortObjectBuilder([REDACTED])")
    }
}
impl fmt::Debug for SortObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SortObject([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007766`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AgentMeta {
    #[serde(rename = "agent_id", default)]
    pub agent_id: Optional<String>,
    #[serde(rename = "agent_version", default)]
    pub agent_version: Optional<String>,
    #[serde(rename = "agent_arn", default)]
    pub agent_arn: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AgentMeta {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["agent_id", "agent_version", "agent_arn"];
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
        if !self.agent_id.is_unset() {
            map.serialize_entry("agent_id", &self.agent_id)?;
        }
        if !self.agent_version.is_unset() {
            map.serialize_entry("agent_version", &self.agent_version)?;
        }
        if !self.agent_arn.is_unset() {
            map.serialize_entry("agent_arn", &self.agent_arn)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AgentMeta {
    pub fn builder() -> AgentMetaBuilder {
        AgentMetaBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007766";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AgentMetaBuilder {
    agent_id: Optional<String>,
    agent_version: Optional<String>,
    agent_arn: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl AgentMetaBuilder {
    pub fn agent_id(mut self, value: Optional<String>) -> Self {
        self.agent_id = value;
        self
    }
    pub fn agent_version(mut self, value: Optional<String>) -> Self {
        self.agent_version = value;
        self
    }
    pub fn agent_arn(mut self, value: Optional<String>) -> Self {
        self.agent_arn = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AgentMeta> {
        Ok(AgentMeta {
            agent_id: self.agent_id,
            agent_version: self.agent_version,
            agent_arn: self.agent_arn,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<AgentMeta> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AgentMeta::parse(value, mode)
    }
}
impl fmt::Debug for AgentMetaBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentMetaBuilder([REDACTED])")
    }
}
impl fmt::Debug for AgentMeta {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentMeta([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007755`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct Metadata {
    #[serde(rename = "app_name", default)]
    pub app_name: Optional<String>,
    #[serde(rename = "app_user", default)]
    pub app_user: Optional<String>,
    #[serde(rename = "ai_model", default)]
    pub ai_model: Optional<String>,
    #[serde(rename = "user_ip", default)]
    pub user_ip: Optional<String>,
    #[serde(rename = "agent_meta", default)]
    pub agent_meta: Optional<AgentMeta>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for Metadata {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["app_name", "app_user", "ai_model", "user_ip", "agent_meta"];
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
        if !self.app_name.is_unset() {
            map.serialize_entry("app_name", &self.app_name)?;
        }
        if !self.app_user.is_unset() {
            map.serialize_entry("app_user", &self.app_user)?;
        }
        if !self.ai_model.is_unset() {
            map.serialize_entry("ai_model", &self.ai_model)?;
        }
        if !self.user_ip.is_unset() {
            map.serialize_entry("user_ip", &self.user_ip)?;
        }
        if !self.agent_meta.is_unset() {
            map.serialize_entry("agent_meta", &self.agent_meta)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl Metadata {
    pub fn builder() -> MetadataBuilder {
        MetadataBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007755";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct MetadataBuilder {
    app_name: Optional<String>,
    app_user: Optional<String>,
    ai_model: Optional<String>,
    user_ip: Optional<String>,
    agent_meta: Optional<AgentMeta>,
    extensions: Extensions<JsonValue>,
}
impl MetadataBuilder {
    pub fn app_name(mut self, value: Optional<String>) -> Self {
        self.app_name = value;
        self
    }
    pub fn app_user(mut self, value: Optional<String>) -> Self {
        self.app_user = value;
        self
    }
    pub fn ai_model(mut self, value: Optional<String>) -> Self {
        self.ai_model = value;
        self
    }
    pub fn user_ip(mut self, value: Optional<String>) -> Self {
        self.user_ip = value;
        self
    }
    pub fn agent_meta(mut self, value: Optional<AgentMeta>) -> Self {
        self.agent_meta = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<Metadata> {
        Ok(Metadata {
            app_name: self.app_name,
            app_user: self.app_user,
            ai_model: self.ai_model,
            user_ip: self.user_ip,
            agent_meta: self.agent_meta,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<Metadata> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        Metadata::parse(value, mode)
    }
}
impl fmt::Debug for MetadataBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MetadataBuilder([REDACTED])")
    }
}
impl fmt::Debug for Metadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Metadata([REDACTED])")
    }
}
