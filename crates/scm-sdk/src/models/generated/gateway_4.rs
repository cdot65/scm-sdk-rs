//! Generated native models. Regenerate with tools/generate_models.py.
#![allow(clippy::large_enum_variant)]
#![allow(unused_imports)]
use super::support::*;
use super::*;
use crate::data::{FiniteNumber, JsonObject, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract for frozen schema `s005433`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCreateVectorStoreRequest {
    #[serde(rename = "file_ids", default)]
    pub file_ids: Optional<Vec<String>>,
    #[serde(rename = "name", default)]
    pub name: Optional<String>,
    #[serde(rename = "expires_after", default)]
    pub expires_after: Optional<GatewayInferenceInputVectorStoreExpirationAfter>,
    #[serde(rename = "chunking_strategy", default)]
    pub chunking_strategy: Optional<GatewayInferenceInputCreateVectorStoreRequestChunkingStrategy>,
    #[serde(rename = "metadata", default)]
    pub metadata: Patch<GatewayInferenceInputCreateVectorStoreRequestMetadata>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputCreateVectorStoreRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "file_ids",
            "name",
            "expires_after",
            "chunking_strategy",
            "metadata",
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
        if !self.file_ids.is_unset() {
            map.serialize_entry("file_ids", &self.file_ids)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.expires_after.is_unset() {
            map.serialize_entry("expires_after", &self.expires_after)?;
        }
        if !self.chunking_strategy.is_unset() {
            map.serialize_entry("chunking_strategy", &self.chunking_strategy)?;
        }
        if !self.metadata.is_unset() {
            map.serialize_entry("metadata", &self.metadata)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputCreateVectorStoreRequest {
    pub fn builder() -> GatewayInferenceInputCreateVectorStoreRequestBuilder {
        GatewayInferenceInputCreateVectorStoreRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005433";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCreateVectorStoreRequestBuilder {
    file_ids: Optional<Vec<String>>,
    name: Optional<String>,
    expires_after: Optional<GatewayInferenceInputVectorStoreExpirationAfter>,
    chunking_strategy: Optional<GatewayInferenceInputCreateVectorStoreRequestChunkingStrategy>,
    metadata: Patch<GatewayInferenceInputCreateVectorStoreRequestMetadata>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputCreateVectorStoreRequestBuilder {
    pub fn file_ids(mut self, value: Optional<Vec<String>>) -> Self {
        self.file_ids = value;
        self
    }
    pub fn name(mut self, value: Optional<String>) -> Self {
        self.name = value;
        self
    }
    pub fn expires_after(
        mut self,
        value: Optional<GatewayInferenceInputVectorStoreExpirationAfter>,
    ) -> Self {
        self.expires_after = value;
        self
    }
    pub fn chunking_strategy(
        mut self,
        value: Optional<GatewayInferenceInputCreateVectorStoreRequestChunkingStrategy>,
    ) -> Self {
        self.chunking_strategy = value;
        self
    }
    pub fn metadata(
        mut self,
        value: Patch<GatewayInferenceInputCreateVectorStoreRequestMetadata>,
    ) -> Self {
        self.metadata = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputCreateVectorStoreRequest> {
        Ok(GatewayInferenceInputCreateVectorStoreRequest {
            file_ids: self.file_ids,
            name: self.name,
            expires_after: self.expires_after,
            chunking_strategy: self.chunking_strategy,
            metadata: self.metadata,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputCreateVectorStoreRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCreateVectorStoreRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCreateVectorStoreRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateVectorStoreRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCreateVectorStoreRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateVectorStoreRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005448`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputCreateVectorStoreRequestChunkingStrategy {
    Variant1(GatewayInferenceInputAutoChunkingStrategyRequestParam),
    Variant2(GatewayInferenceInputStaticChunkingStrategyRequestParam),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputCreateVectorStoreRequestChunkingStrategy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateVectorStoreRequestChunkingStrategy([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005464`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceInputCreateVectorStoreRequestMetadata(
    Intersection<GatewayInferenceInputCreateVectorStoreRequestMetadataLeft, GatewayJsonObject>,
);
impl GatewayInferenceInputCreateVectorStoreRequestMetadata {
    pub fn new(
        left: GatewayInferenceInputCreateVectorStoreRequestMetadataLeft,
        right: GatewayJsonObject,
    ) -> crate::Result<Self> {
        Intersection::new(left, right).map(Self)
    }
    pub fn left(&self) -> &GatewayInferenceInputCreateVectorStoreRequestMetadataLeft {
        self.0.left()
    }
    pub fn right(&self) -> &GatewayJsonObject {
        self.0.right()
    }
}
impl fmt::Debug for GatewayInferenceInputCreateVectorStoreRequestMetadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateVectorStoreRequestMetadata([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005465`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCreateVectorStoreRequestMetadataLeft {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputCreateVectorStoreRequestMetadataLeft {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputCreateVectorStoreRequestMetadataLeft {
    pub fn builder() -> GatewayInferenceInputCreateVectorStoreRequestMetadataLeftBuilder {
        GatewayInferenceInputCreateVectorStoreRequestMetadataLeftBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005465";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCreateVectorStoreRequestMetadataLeftBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputCreateVectorStoreRequestMetadataLeftBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputCreateVectorStoreRequestMetadataLeft> {
        Ok(GatewayInferenceInputCreateVectorStoreRequestMetadataLeft {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputCreateVectorStoreRequestMetadataLeft> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCreateVectorStoreRequestMetadataLeft::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCreateVectorStoreRequestMetadataLeftBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateVectorStoreRequestMetadataLeftBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCreateVectorStoreRequestMetadataLeft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCreateVectorStoreRequestMetadataLeft([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005845`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCustomLog {
    #[serde(rename = "request")]
    pub request: GatewayInferenceInputCustomLogRequest,
    #[serde(rename = "response")]
    pub response: GatewayInferenceInputCustomLogResponse,
    #[serde(rename = "metadata", default)]
    pub metadata: Optional<GatewayInferenceInputCustomLogMetadata>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputCustomLog {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["request", "response", "metadata"];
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
        map.serialize_entry("request", &self.request)?;
        map.serialize_entry("response", &self.response)?;
        if !self.metadata.is_unset() {
            map.serialize_entry("metadata", &self.metadata)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputCustomLog {
    pub fn builder() -> GatewayInferenceInputCustomLogBuilder {
        GatewayInferenceInputCustomLogBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005845";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCustomLogBuilder {
    request: Option<GatewayInferenceInputCustomLogRequest>,
    response: Option<GatewayInferenceInputCustomLogResponse>,
    metadata: Optional<GatewayInferenceInputCustomLogMetadata>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputCustomLogBuilder {
    pub fn request(mut self, value: GatewayInferenceInputCustomLogRequest) -> Self {
        self.request = Some(value);
        self
    }
    pub fn response(mut self, value: GatewayInferenceInputCustomLogResponse) -> Self {
        self.response = Some(value);
        self
    }
    pub fn metadata(mut self, value: Optional<GatewayInferenceInputCustomLogMetadata>) -> Self {
        self.metadata = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputCustomLog> {
        Ok(GatewayInferenceInputCustomLog {
            request: self
                .request
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            response: self
                .response
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            metadata: self.metadata,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputCustomLog> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCustomLog::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCustomLogBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCustomLogBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCustomLog {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCustomLog([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005872`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceInputCustomLogMetadata(
    Intersection<GatewayInferenceInputCustomLogMetadataLeft, GatewayJsonObject>,
);
impl GatewayInferenceInputCustomLogMetadata {
    pub fn new(
        left: GatewayInferenceInputCustomLogMetadataLeft,
        right: GatewayJsonObject,
    ) -> crate::Result<Self> {
        Intersection::new(left, right).map(Self)
    }
    pub fn left(&self) -> &GatewayInferenceInputCustomLogMetadataLeft {
        self.0.left()
    }
    pub fn right(&self) -> &GatewayJsonObject {
        self.0.right()
    }
}
impl fmt::Debug for GatewayInferenceInputCustomLogMetadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCustomLogMetadata([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005873`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCustomLogMetadataLeft {
    #[serde(rename = "trace_id", default)]
    pub trace_id: Optional<String>,
    #[serde(rename = "span_id", default)]
    pub span_id: Optional<String>,
    #[serde(rename = "span_name", default)]
    pub span_name: Optional<String>,
    #[serde(rename = "additionalProperties", default)]
    pub additional_properties: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputCustomLogMetadataLeft {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["trace_id", "span_id", "span_name", "additionalProperties"];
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
        if !self.trace_id.is_unset() {
            map.serialize_entry("trace_id", &self.trace_id)?;
        }
        if !self.span_id.is_unset() {
            map.serialize_entry("span_id", &self.span_id)?;
        }
        if !self.span_name.is_unset() {
            map.serialize_entry("span_name", &self.span_name)?;
        }
        if !self.additional_properties.is_unset() {
            map.serialize_entry("additionalProperties", &self.additional_properties)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputCustomLogMetadataLeft {
    pub fn builder() -> GatewayInferenceInputCustomLogMetadataLeftBuilder {
        GatewayInferenceInputCustomLogMetadataLeftBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005873";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCustomLogMetadataLeftBuilder {
    trace_id: Optional<String>,
    span_id: Optional<String>,
    span_name: Optional<String>,
    additional_properties: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputCustomLogMetadataLeftBuilder {
    pub fn trace_id(mut self, value: Optional<String>) -> Self {
        self.trace_id = value;
        self
    }
    pub fn span_id(mut self, value: Optional<String>) -> Self {
        self.span_id = value;
        self
    }
    pub fn span_name(mut self, value: Optional<String>) -> Self {
        self.span_name = value;
        self
    }
    pub fn additional_properties(mut self, value: Optional<String>) -> Self {
        self.additional_properties = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputCustomLogMetadataLeft> {
        Ok(GatewayInferenceInputCustomLogMetadataLeft {
            trace_id: self.trace_id,
            span_id: self.span_id,
            span_name: self.span_name,
            additional_properties: self.additional_properties,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputCustomLogMetadataLeft> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCustomLogMetadataLeft::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCustomLogMetadataLeftBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCustomLogMetadataLeftBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCustomLogMetadataLeft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCustomLogMetadataLeft([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005848`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCustomLogRequest {
    #[serde(rename = "url")]
    pub url: String,
    #[serde(rename = "method", default)]
    pub method: Optional<String>,
    #[serde(rename = "headers", default)]
    pub headers: Optional<GatewayInferenceInputCustomLogRequestHeaders>,
    #[serde(rename = "body")]
    pub body: GatewayInferenceInputCustomLogRequestBody,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputCustomLogRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["url", "method", "headers", "body"];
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
        if !self.method.is_unset() {
            map.serialize_entry("method", &self.method)?;
        }
        if !self.headers.is_unset() {
            map.serialize_entry("headers", &self.headers)?;
        }
        map.serialize_entry("body", &self.body)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputCustomLogRequest {
    pub fn builder() -> GatewayInferenceInputCustomLogRequestBuilder {
        GatewayInferenceInputCustomLogRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005848";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCustomLogRequestBuilder {
    url: Option<String>,
    method: Optional<String>,
    headers: Optional<GatewayInferenceInputCustomLogRequestHeaders>,
    body: Option<GatewayInferenceInputCustomLogRequestBody>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputCustomLogRequestBuilder {
    pub fn url(mut self, value: String) -> Self {
        self.url = Some(value);
        self
    }
    pub fn method(mut self, value: Optional<String>) -> Self {
        self.method = value;
        self
    }
    pub fn headers(
        mut self,
        value: Optional<GatewayInferenceInputCustomLogRequestHeaders>,
    ) -> Self {
        self.headers = value;
        self
    }
    pub fn body(mut self, value: GatewayInferenceInputCustomLogRequestBody) -> Self {
        self.body = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputCustomLogRequest> {
        Ok(GatewayInferenceInputCustomLogRequest {
            url: self
                .url
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            method: self.method,
            headers: self.headers,
            body: self
                .body
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputCustomLogRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCustomLogRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCustomLogRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCustomLogRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCustomLogRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCustomLogRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005857`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceInputCustomLogRequestBody(
    Intersection<GatewayInferenceInputCustomLogRequestBodyLeft, GatewayJsonObject>,
);
impl GatewayInferenceInputCustomLogRequestBody {
    pub fn new(
        left: GatewayInferenceInputCustomLogRequestBodyLeft,
        right: GatewayJsonObject,
    ) -> crate::Result<Self> {
        Intersection::new(left, right).map(Self)
    }
    pub fn left(&self) -> &GatewayInferenceInputCustomLogRequestBodyLeft {
        self.0.left()
    }
    pub fn right(&self) -> &GatewayJsonObject {
        self.0.right()
    }
}
impl fmt::Debug for GatewayInferenceInputCustomLogRequestBody {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCustomLogRequestBody([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005858`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCustomLogRequestBodyLeft {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputCustomLogRequestBodyLeft {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputCustomLogRequestBodyLeft {
    pub fn builder() -> GatewayInferenceInputCustomLogRequestBodyLeftBuilder {
        GatewayInferenceInputCustomLogRequestBodyLeftBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005858";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCustomLogRequestBodyLeftBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputCustomLogRequestBodyLeftBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputCustomLogRequestBodyLeft> {
        Ok(GatewayInferenceInputCustomLogRequestBodyLeft {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputCustomLogRequestBodyLeft> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCustomLogRequestBodyLeft::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCustomLogRequestBodyLeftBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCustomLogRequestBodyLeftBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCustomLogRequestBodyLeft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCustomLogRequestBodyLeft([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005854`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceInputCustomLogRequestHeaders(
    Intersection<GatewayInferenceInputCustomLogRequestHeadersLeft, GatewayJsonObject>,
);
impl GatewayInferenceInputCustomLogRequestHeaders {
    pub fn new(
        left: GatewayInferenceInputCustomLogRequestHeadersLeft,
        right: GatewayJsonObject,
    ) -> crate::Result<Self> {
        Intersection::new(left, right).map(Self)
    }
    pub fn left(&self) -> &GatewayInferenceInputCustomLogRequestHeadersLeft {
        self.0.left()
    }
    pub fn right(&self) -> &GatewayJsonObject {
        self.0.right()
    }
}
impl fmt::Debug for GatewayInferenceInputCustomLogRequestHeaders {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCustomLogRequestHeaders([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005855`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCustomLogRequestHeadersLeft {
    #[serde(flatten)]
    pub extensions: Extensions<OpenValue<String>>,
}
impl Serialize for GatewayInferenceInputCustomLogRequestHeadersLeft {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputCustomLogRequestHeadersLeft {
    pub fn builder() -> GatewayInferenceInputCustomLogRequestHeadersLeftBuilder {
        GatewayInferenceInputCustomLogRequestHeadersLeftBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005855";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCustomLogRequestHeadersLeftBuilder {
    extensions: Extensions<OpenValue<String>>,
}
impl GatewayInferenceInputCustomLogRequestHeadersLeftBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: OpenValue<String>) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputCustomLogRequestHeadersLeft> {
        Ok(GatewayInferenceInputCustomLogRequestHeadersLeft {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputCustomLogRequestHeadersLeft> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCustomLogRequestHeadersLeft::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCustomLogRequestHeadersLeftBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCustomLogRequestHeadersLeftBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCustomLogRequestHeadersLeft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCustomLogRequestHeadersLeft([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005859`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCustomLogResponse {
    #[serde(rename = "status", default)]
    pub status: Optional<FiniteNumber>,
    #[serde(rename = "headers", default)]
    pub headers: Optional<GatewayInferenceInputCustomLogResponseHeaders>,
    #[serde(rename = "body")]
    pub body: GatewayInferenceInputCustomLogResponseBody,
    #[serde(rename = "response_time", default)]
    pub response_time: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputCustomLogResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["status", "headers", "body", "response_time"];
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
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        if !self.headers.is_unset() {
            map.serialize_entry("headers", &self.headers)?;
        }
        map.serialize_entry("body", &self.body)?;
        if !self.response_time.is_unset() {
            map.serialize_entry("response_time", &self.response_time)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputCustomLogResponse {
    pub fn builder() -> GatewayInferenceInputCustomLogResponseBuilder {
        GatewayInferenceInputCustomLogResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005859";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCustomLogResponseBuilder {
    status: Optional<FiniteNumber>,
    headers: Optional<GatewayInferenceInputCustomLogResponseHeaders>,
    body: Option<GatewayInferenceInputCustomLogResponseBody>,
    response_time: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputCustomLogResponseBuilder {
    pub fn status(mut self, value: Optional<FiniteNumber>) -> Self {
        self.status = value;
        self
    }
    pub fn headers(
        mut self,
        value: Optional<GatewayInferenceInputCustomLogResponseHeaders>,
    ) -> Self {
        self.headers = value;
        self
    }
    pub fn body(mut self, value: GatewayInferenceInputCustomLogResponseBody) -> Self {
        self.body = Some(value);
        self
    }
    pub fn response_time(mut self, value: Optional<FiniteNumber>) -> Self {
        self.response_time = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputCustomLogResponse> {
        Ok(GatewayInferenceInputCustomLogResponse {
            status: self.status,
            headers: self.headers,
            body: self
                .body
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            response_time: self.response_time,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputCustomLogResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCustomLogResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCustomLogResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCustomLogResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCustomLogResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCustomLogResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005867`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceInputCustomLogResponseBody(
    Intersection<GatewayInferenceInputCustomLogResponseBodyLeft, GatewayJsonObject>,
);
impl GatewayInferenceInputCustomLogResponseBody {
    pub fn new(
        left: GatewayInferenceInputCustomLogResponseBodyLeft,
        right: GatewayJsonObject,
    ) -> crate::Result<Self> {
        Intersection::new(left, right).map(Self)
    }
    pub fn left(&self) -> &GatewayInferenceInputCustomLogResponseBodyLeft {
        self.0.left()
    }
    pub fn right(&self) -> &GatewayJsonObject {
        self.0.right()
    }
}
impl fmt::Debug for GatewayInferenceInputCustomLogResponseBody {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCustomLogResponseBody([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005868`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCustomLogResponseBodyLeft {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputCustomLogResponseBodyLeft {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputCustomLogResponseBodyLeft {
    pub fn builder() -> GatewayInferenceInputCustomLogResponseBodyLeftBuilder {
        GatewayInferenceInputCustomLogResponseBodyLeftBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005868";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCustomLogResponseBodyLeftBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputCustomLogResponseBodyLeftBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputCustomLogResponseBodyLeft> {
        Ok(GatewayInferenceInputCustomLogResponseBodyLeft {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputCustomLogResponseBodyLeft> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCustomLogResponseBodyLeft::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCustomLogResponseBodyLeftBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCustomLogResponseBodyLeftBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCustomLogResponseBodyLeft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCustomLogResponseBodyLeft([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005864`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceInputCustomLogResponseHeaders(
    Intersection<GatewayInferenceInputCustomLogResponseHeadersLeft, GatewayJsonObject>,
);
impl GatewayInferenceInputCustomLogResponseHeaders {
    pub fn new(
        left: GatewayInferenceInputCustomLogResponseHeadersLeft,
        right: GatewayJsonObject,
    ) -> crate::Result<Self> {
        Intersection::new(left, right).map(Self)
    }
    pub fn left(&self) -> &GatewayInferenceInputCustomLogResponseHeadersLeft {
        self.0.left()
    }
    pub fn right(&self) -> &GatewayJsonObject {
        self.0.right()
    }
}
impl fmt::Debug for GatewayInferenceInputCustomLogResponseHeaders {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCustomLogResponseHeaders([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005865`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputCustomLogResponseHeadersLeft {
    #[serde(flatten)]
    pub extensions: Extensions<OpenValue<String>>,
}
impl Serialize for GatewayInferenceInputCustomLogResponseHeadersLeft {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputCustomLogResponseHeadersLeft {
    pub fn builder() -> GatewayInferenceInputCustomLogResponseHeadersLeftBuilder {
        GatewayInferenceInputCustomLogResponseHeadersLeftBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005865";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputCustomLogResponseHeadersLeftBuilder {
    extensions: Extensions<OpenValue<String>>,
}
impl GatewayInferenceInputCustomLogResponseHeadersLeftBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: OpenValue<String>) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputCustomLogResponseHeadersLeft> {
        Ok(GatewayInferenceInputCustomLogResponseHeadersLeft {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputCustomLogResponseHeadersLeft> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputCustomLogResponseHeadersLeft::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputCustomLogResponseHeadersLeftBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCustomLogResponseHeadersLeftBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputCustomLogResponseHeadersLeft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputCustomLogResponseHeadersLeft([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003731`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputDoubleClick {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputDoubleClickType,
    #[serde(rename = "x")]
    pub x: FiniteNumber,
    #[serde(rename = "y")]
    pub y: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputDoubleClick {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "x", "y"];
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
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("x", &self.x)?;
        map.serialize_entry("y", &self.y)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputDoubleClick {
    pub fn builder() -> GatewayInferenceInputDoubleClickBuilder {
        GatewayInferenceInputDoubleClickBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003731";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputDoubleClickBuilder {
    r#type: Option<GatewayInferenceInputDoubleClickType>,
    x: Option<FiniteNumber>,
    y: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputDoubleClickBuilder {
    pub fn r#type(mut self, value: GatewayInferenceInputDoubleClickType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn x(mut self, value: FiniteNumber) -> Self {
        self.x = Some(value);
        self
    }
    pub fn y(mut self, value: FiniteNumber) -> Self {
        self.y = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputDoubleClick> {
        Ok(GatewayInferenceInputDoubleClick {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            x: self
                .x
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            y: self
                .y
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputDoubleClick> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputDoubleClick::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputDoubleClickBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputDoubleClickBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputDoubleClick {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputDoubleClick([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003734`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputDoubleClickType {
    DoubleClick,
}
impl GatewayInferenceInputDoubleClickType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::DoubleClick => "double_click",
        }
    }
}
impl Serialize for GatewayInferenceInputDoubleClickType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputDoubleClickType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "double_click" => Ok(Self::DoubleClick),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputDoubleClickType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputDoubleClickType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003737`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputDrag {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputDragType,
    #[serde(rename = "path")]
    pub path: Vec<GatewayInferenceInputCoordinate>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputDrag {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "path"];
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
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("path", &self.path)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputDrag {
    pub fn builder() -> GatewayInferenceInputDragBuilder {
        GatewayInferenceInputDragBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003737";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputDragBuilder {
    r#type: Option<GatewayInferenceInputDragType>,
    path: Option<Vec<GatewayInferenceInputCoordinate>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputDragBuilder {
    pub fn r#type(mut self, value: GatewayInferenceInputDragType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn path(mut self, value: Vec<GatewayInferenceInputCoordinate>) -> Self {
        self.path = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputDrag> {
        Ok(GatewayInferenceInputDrag {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            path: self
                .path
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputDrag> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputDrag::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputDragBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputDragBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputDrag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputDrag([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003740`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputDragType {
    Drag,
}
impl GatewayInferenceInputDragType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Drag => "drag",
        }
    }
}
impl Serialize for GatewayInferenceInputDragType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputDragType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "drag" => Ok(Self::Drag),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputDragType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputDragType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003569`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputEasyInputMessage {
    #[serde(rename = "role")]
    pub role: GatewayInferenceInputEasyInputMessageRole,
    #[serde(rename = "content")]
    pub content: GatewayInferenceInputEasyInputMessageContent,
    #[serde(rename = "type", default)]
    pub r#type: Optional<GatewayInferenceInputEasyInputMessageType>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputEasyInputMessage {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["role", "content", "type"];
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
        map.serialize_entry("role", &self.role)?;
        map.serialize_entry("content", &self.content)?;
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputEasyInputMessage {
    pub fn builder() -> GatewayInferenceInputEasyInputMessageBuilder {
        GatewayInferenceInputEasyInputMessageBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003569";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputEasyInputMessageBuilder {
    role: Option<GatewayInferenceInputEasyInputMessageRole>,
    content: Option<GatewayInferenceInputEasyInputMessageContent>,
    r#type: Optional<GatewayInferenceInputEasyInputMessageType>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputEasyInputMessageBuilder {
    pub fn role(mut self, value: GatewayInferenceInputEasyInputMessageRole) -> Self {
        self.role = Some(value);
        self
    }
    pub fn content(mut self, value: GatewayInferenceInputEasyInputMessageContent) -> Self {
        self.content = Some(value);
        self
    }
    pub fn r#type(mut self, value: Optional<GatewayInferenceInputEasyInputMessageType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputEasyInputMessage> {
        Ok(GatewayInferenceInputEasyInputMessage {
            role: self
                .role
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            content: self
                .content
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputEasyInputMessage> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputEasyInputMessage::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputEasyInputMessageBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputEasyInputMessageBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputEasyInputMessage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputEasyInputMessage([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003577`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputEasyInputMessageContent {
    Variant1(String),
    Variant2(GatewayInferenceInputInputMessageContentList),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputEasyInputMessageContent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputEasyInputMessageContent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003572`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputEasyInputMessageRole {
    User,
    Assistant,
    System,
    Developer,
    Unknown(String),
}
impl GatewayInferenceInputEasyInputMessageRole {
    pub fn as_str(&self) -> &str {
        match self {
            Self::User => "user",
            Self::Assistant => "assistant",
            Self::System => "system",
            Self::Developer => "developer",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputEasyInputMessageRole {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputEasyInputMessageRole {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "user" => Self::User,
            "assistant" => Self::Assistant,
            "system" => Self::System,
            "developer" => Self::Developer,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputEasyInputMessageRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputEasyInputMessageRole([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003613`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputEasyInputMessageType {
    Message,
}
impl GatewayInferenceInputEasyInputMessageType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Message => "message",
        }
    }
}
impl Serialize for GatewayInferenceInputEasyInputMessageType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputEasyInputMessageType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "message" => Ok(Self::Message),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputEasyInputMessageType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputEasyInputMessageType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005814`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputFeedbackRequest {
    #[serde(rename = "trace_id")]
    pub trace_id: String,
    #[serde(rename = "value")]
    pub value: FiniteNumber,
    #[serde(rename = "weight", default)]
    pub weight: Optional<FiniteNumber>,
    #[serde(rename = "metadata", default)]
    pub metadata: Optional<GatewayInferenceInputFeedbackRequestMetadata>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputFeedbackRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["trace_id", "value", "weight", "metadata"];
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
        map.serialize_entry("trace_id", &self.trace_id)?;
        map.serialize_entry("value", &self.value)?;
        if !self.weight.is_unset() {
            map.serialize_entry("weight", &self.weight)?;
        }
        if !self.metadata.is_unset() {
            map.serialize_entry("metadata", &self.metadata)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputFeedbackRequest {
    pub fn builder() -> GatewayInferenceInputFeedbackRequestBuilder {
        GatewayInferenceInputFeedbackRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005814";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputFeedbackRequestBuilder {
    trace_id: Option<String>,
    value: Option<FiniteNumber>,
    weight: Optional<FiniteNumber>,
    metadata: Optional<GatewayInferenceInputFeedbackRequestMetadata>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputFeedbackRequestBuilder {
    pub fn trace_id(mut self, value: String) -> Self {
        self.trace_id = Some(value);
        self
    }
    pub fn value(mut self, value: FiniteNumber) -> Self {
        self.value = Some(value);
        self
    }
    pub fn weight(mut self, value: Optional<FiniteNumber>) -> Self {
        self.weight = value;
        self
    }
    pub fn metadata(
        mut self,
        value: Optional<GatewayInferenceInputFeedbackRequestMetadata>,
    ) -> Self {
        self.metadata = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputFeedbackRequest> {
        Ok(GatewayInferenceInputFeedbackRequest {
            trace_id: self
                .trace_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            value: self
                .value
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            weight: self.weight,
            metadata: self.metadata,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputFeedbackRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputFeedbackRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputFeedbackRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFeedbackRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputFeedbackRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFeedbackRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005822`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceInputFeedbackRequestMetadata(
    Intersection<GatewayInferenceInputFeedbackRequestMetadataLeft, GatewayJsonObject>,
);
impl GatewayInferenceInputFeedbackRequestMetadata {
    pub fn new(
        left: GatewayInferenceInputFeedbackRequestMetadataLeft,
        right: GatewayJsonObject,
    ) -> crate::Result<Self> {
        Intersection::new(left, right).map(Self)
    }
    pub fn left(&self) -> &GatewayInferenceInputFeedbackRequestMetadataLeft {
        self.0.left()
    }
    pub fn right(&self) -> &GatewayJsonObject {
        self.0.right()
    }
}
impl fmt::Debug for GatewayInferenceInputFeedbackRequestMetadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFeedbackRequestMetadata([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005823`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputFeedbackRequestMetadataLeft {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputFeedbackRequestMetadataLeft {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputFeedbackRequestMetadataLeft {
    pub fn builder() -> GatewayInferenceInputFeedbackRequestMetadataLeftBuilder {
        GatewayInferenceInputFeedbackRequestMetadataLeftBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005823";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputFeedbackRequestMetadataLeftBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputFeedbackRequestMetadataLeftBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputFeedbackRequestMetadataLeft> {
        Ok(GatewayInferenceInputFeedbackRequestMetadataLeft {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputFeedbackRequestMetadataLeft> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputFeedbackRequestMetadataLeft::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputFeedbackRequestMetadataLeftBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFeedbackRequestMetadataLeftBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputFeedbackRequestMetadataLeft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFeedbackRequestMetadataLeft([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005834`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputFeedbackUpdateRequest {
    #[serde(rename = "value")]
    pub value: FiniteNumber,
    #[serde(rename = "weight", default)]
    pub weight: Optional<FiniteNumber>,
    #[serde(rename = "metadata", default)]
    pub metadata: Optional<GatewayInferenceInputFeedbackUpdateRequestMetadata>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputFeedbackUpdateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["value", "weight", "metadata"];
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
        map.serialize_entry("value", &self.value)?;
        if !self.weight.is_unset() {
            map.serialize_entry("weight", &self.weight)?;
        }
        if !self.metadata.is_unset() {
            map.serialize_entry("metadata", &self.metadata)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputFeedbackUpdateRequest {
    pub fn builder() -> GatewayInferenceInputFeedbackUpdateRequestBuilder {
        GatewayInferenceInputFeedbackUpdateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005834";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputFeedbackUpdateRequestBuilder {
    value: Option<FiniteNumber>,
    weight: Optional<FiniteNumber>,
    metadata: Optional<GatewayInferenceInputFeedbackUpdateRequestMetadata>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputFeedbackUpdateRequestBuilder {
    pub fn value(mut self, value: FiniteNumber) -> Self {
        self.value = Some(value);
        self
    }
    pub fn weight(mut self, value: Optional<FiniteNumber>) -> Self {
        self.weight = value;
        self
    }
    pub fn metadata(
        mut self,
        value: Optional<GatewayInferenceInputFeedbackUpdateRequestMetadata>,
    ) -> Self {
        self.metadata = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputFeedbackUpdateRequest> {
        Ok(GatewayInferenceInputFeedbackUpdateRequest {
            value: self
                .value
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            weight: self.weight,
            metadata: self.metadata,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputFeedbackUpdateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputFeedbackUpdateRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputFeedbackUpdateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFeedbackUpdateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputFeedbackUpdateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFeedbackUpdateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005841`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceInputFeedbackUpdateRequestMetadata(
    Intersection<GatewayInferenceInputFeedbackUpdateRequestMetadataLeft, GatewayJsonObject>,
);
impl GatewayInferenceInputFeedbackUpdateRequestMetadata {
    pub fn new(
        left: GatewayInferenceInputFeedbackUpdateRequestMetadataLeft,
        right: GatewayJsonObject,
    ) -> crate::Result<Self> {
        Intersection::new(left, right).map(Self)
    }
    pub fn left(&self) -> &GatewayInferenceInputFeedbackUpdateRequestMetadataLeft {
        self.0.left()
    }
    pub fn right(&self) -> &GatewayJsonObject {
        self.0.right()
    }
}
impl fmt::Debug for GatewayInferenceInputFeedbackUpdateRequestMetadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFeedbackUpdateRequestMetadata([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005842`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputFeedbackUpdateRequestMetadataLeft {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputFeedbackUpdateRequestMetadataLeft {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputFeedbackUpdateRequestMetadataLeft {
    pub fn builder() -> GatewayInferenceInputFeedbackUpdateRequestMetadataLeftBuilder {
        GatewayInferenceInputFeedbackUpdateRequestMetadataLeftBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005842";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputFeedbackUpdateRequestMetadataLeftBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputFeedbackUpdateRequestMetadataLeftBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputFeedbackUpdateRequestMetadataLeft> {
        Ok(GatewayInferenceInputFeedbackUpdateRequestMetadataLeft {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputFeedbackUpdateRequestMetadataLeft> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputFeedbackUpdateRequestMetadataLeft::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputFeedbackUpdateRequestMetadataLeftBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFeedbackUpdateRequestMetadataLeftBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputFeedbackUpdateRequestMetadataLeft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFeedbackUpdateRequestMetadataLeft([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005317`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputFile {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputFileType,
    #[serde(rename = "file_id", default)]
    pub file_id: Optional<String>,
    #[serde(rename = "filename", default)]
    pub filename: Optional<String>,
    #[serde(rename = "file_data", default)]
    pub file_data: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputFile {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "file_id", "filename", "file_data"];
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
        map.serialize_entry("type", &self.r#type)?;
        if !self.file_id.is_unset() {
            map.serialize_entry("file_id", &self.file_id)?;
        }
        if !self.filename.is_unset() {
            map.serialize_entry("filename", &self.filename)?;
        }
        if !self.file_data.is_unset() {
            map.serialize_entry("file_data", &self.file_data)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputFile {
    pub fn builder() -> GatewayInferenceInputFileBuilder {
        GatewayInferenceInputFileBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005317";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputFileBuilder {
    r#type: Option<GatewayInferenceInputFileType>,
    file_id: Optional<String>,
    filename: Optional<String>,
    file_data: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputFileBuilder {
    pub fn r#type(mut self, value: GatewayInferenceInputFileType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn file_id(mut self, value: Optional<String>) -> Self {
        self.file_id = value;
        self
    }
    pub fn filename(mut self, value: Optional<String>) -> Self {
        self.filename = value;
        self
    }
    pub fn file_data(mut self, value: Optional<String>) -> Self {
        self.file_data = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputFile> {
        Ok(GatewayInferenceInputFile {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            file_id: self.file_id,
            filename: self.filename,
            file_data: self.file_data,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputFile> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputFile::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputFileBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFileBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFile([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003647`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputFileCitation {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputFileCitationType,
    #[serde(rename = "index")]
    pub index: FiniteNumber,
    #[serde(rename = "file_id")]
    pub file_id: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputFileCitation {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "index", "file_id"];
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
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("index", &self.index)?;
        map.serialize_entry("file_id", &self.file_id)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputFileCitation {
    pub fn builder() -> GatewayInferenceInputFileCitationBuilder {
        GatewayInferenceInputFileCitationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003647";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputFileCitationBuilder {
    r#type: Option<GatewayInferenceInputFileCitationType>,
    index: Option<FiniteNumber>,
    file_id: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputFileCitationBuilder {
    pub fn r#type(mut self, value: GatewayInferenceInputFileCitationType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn index(mut self, value: FiniteNumber) -> Self {
        self.index = Some(value);
        self
    }
    pub fn file_id(mut self, value: String) -> Self {
        self.file_id = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputFileCitation> {
        Ok(GatewayInferenceInputFileCitation {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            index: self
                .index
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            file_id: self
                .file_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputFileCitation> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputFileCitation::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputFileCitationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFileCitationBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputFileCitation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFileCitation([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003650`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputFileCitationType {
    FileCitation,
}
impl GatewayInferenceInputFileCitationType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::FileCitation => "file_citation",
        }
    }
}
impl Serialize for GatewayInferenceInputFileCitationType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputFileCitationType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "file_citation" => Ok(Self::FileCitation),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputFileCitationType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFileCitationType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003661`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputFilePath {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputFilePathType,
    #[serde(rename = "file_id")]
    pub file_id: String,
    #[serde(rename = "index")]
    pub index: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputFilePath {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "file_id", "index"];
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
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("file_id", &self.file_id)?;
        map.serialize_entry("index", &self.index)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputFilePath {
    pub fn builder() -> GatewayInferenceInputFilePathBuilder {
        GatewayInferenceInputFilePathBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003661";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputFilePathBuilder {
    r#type: Option<GatewayInferenceInputFilePathType>,
    file_id: Option<String>,
    index: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputFilePathBuilder {
    pub fn r#type(mut self, value: GatewayInferenceInputFilePathType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn file_id(mut self, value: String) -> Self {
        self.file_id = Some(value);
        self
    }
    pub fn index(mut self, value: FiniteNumber) -> Self {
        self.index = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputFilePath> {
        Ok(GatewayInferenceInputFilePath {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            file_id: self
                .file_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            index: self
                .index
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputFilePath> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputFilePath::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputFilePathBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFilePathBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputFilePath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFilePath([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003664`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputFilePathType {
    FilePath,
}
impl GatewayInferenceInputFilePathType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::FilePath => "file_path",
        }
    }
}
impl Serialize for GatewayInferenceInputFilePathType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputFilePathType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "file_path" => Ok(Self::FilePath),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputFilePathType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFilePathType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003448`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputFileSearchTool {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputFileSearchToolType,
    #[serde(rename = "vector_store_ids")]
    pub vector_store_ids: Vec<String>,
    #[serde(rename = "max_num_results", default)]
    pub max_num_results: Optional<FiniteNumber>,
    #[serde(rename = "filters", default)]
    pub filters: Optional<GatewayInferenceInputFileSearchToolFilters>,
    #[serde(rename = "ranking_options", default)]
    pub ranking_options: Optional<GatewayInferenceInputFileSearchToolRankingOptions>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputFileSearchTool {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "type",
            "vector_store_ids",
            "max_num_results",
            "filters",
            "ranking_options",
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
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("vector_store_ids", &self.vector_store_ids)?;
        if !self.max_num_results.is_unset() {
            map.serialize_entry("max_num_results", &self.max_num_results)?;
        }
        if !self.filters.is_unset() {
            map.serialize_entry("filters", &self.filters)?;
        }
        if !self.ranking_options.is_unset() {
            map.serialize_entry("ranking_options", &self.ranking_options)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputFileSearchTool {
    pub fn builder() -> GatewayInferenceInputFileSearchToolBuilder {
        GatewayInferenceInputFileSearchToolBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003448";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputFileSearchToolBuilder {
    r#type: Option<GatewayInferenceInputFileSearchToolType>,
    vector_store_ids: Option<Vec<String>>,
    max_num_results: Optional<FiniteNumber>,
    filters: Optional<GatewayInferenceInputFileSearchToolFilters>,
    ranking_options: Optional<GatewayInferenceInputFileSearchToolRankingOptions>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputFileSearchToolBuilder {
    pub fn r#type(mut self, value: GatewayInferenceInputFileSearchToolType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn vector_store_ids(mut self, value: Vec<String>) -> Self {
        self.vector_store_ids = Some(value);
        self
    }
    pub fn max_num_results(mut self, value: Optional<FiniteNumber>) -> Self {
        self.max_num_results = value;
        self
    }
    pub fn filters(mut self, value: Optional<GatewayInferenceInputFileSearchToolFilters>) -> Self {
        self.filters = value;
        self
    }
    pub fn ranking_options(
        mut self,
        value: Optional<GatewayInferenceInputFileSearchToolRankingOptions>,
    ) -> Self {
        self.ranking_options = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputFileSearchTool> {
        Ok(GatewayInferenceInputFileSearchTool {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            vector_store_ids: self
                .vector_store_ids
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            max_num_results: self.max_num_results,
            filters: self.filters,
            ranking_options: self.ranking_options,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputFileSearchTool> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputFileSearchTool::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputFileSearchToolBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFileSearchToolBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputFileSearchTool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFileSearchTool([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003676`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputFileSearchToolCall {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputFileSearchToolCallType,
    #[serde(rename = "status")]
    pub status: GatewayInferenceInputFileSearchToolCallStatus,
    #[serde(rename = "queries")]
    pub queries: Vec<String>,
    #[serde(rename = "results", default)]
    pub results: Patch<Vec<GatewayInferenceInputFileSearchToolCallResultsItem>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputFileSearchToolCall {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "type", "status", "queries", "results"];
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
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("status", &self.status)?;
        map.serialize_entry("queries", &self.queries)?;
        if !self.results.is_unset() {
            map.serialize_entry("results", &self.results)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputFileSearchToolCall {
    pub fn builder() -> GatewayInferenceInputFileSearchToolCallBuilder {
        GatewayInferenceInputFileSearchToolCallBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003676";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputFileSearchToolCallBuilder {
    id: Option<String>,
    r#type: Option<GatewayInferenceInputFileSearchToolCallType>,
    status: Option<GatewayInferenceInputFileSearchToolCallStatus>,
    queries: Option<Vec<String>>,
    results: Patch<Vec<GatewayInferenceInputFileSearchToolCallResultsItem>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputFileSearchToolCallBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn r#type(mut self, value: GatewayInferenceInputFileSearchToolCallType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn status(mut self, value: GatewayInferenceInputFileSearchToolCallStatus) -> Self {
        self.status = Some(value);
        self
    }
    pub fn queries(mut self, value: Vec<String>) -> Self {
        self.queries = Some(value);
        self
    }
    pub fn results(
        mut self,
        value: Patch<Vec<GatewayInferenceInputFileSearchToolCallResultsItem>>,
    ) -> Self {
        self.results = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputFileSearchToolCall> {
        Ok(GatewayInferenceInputFileSearchToolCall {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            queries: self
                .queries
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            results: self.results,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputFileSearchToolCall> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputFileSearchToolCall::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputFileSearchToolCallBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFileSearchToolCallBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputFileSearchToolCall {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFileSearchToolCall([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003692`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputFileSearchToolCallResultsItem {
    #[serde(rename = "file_id", default)]
    pub file_id: Optional<String>,
    #[serde(rename = "text", default)]
    pub text: Optional<String>,
    #[serde(rename = "filename", default)]
    pub filename: Optional<String>,
    #[serde(rename = "attributes", default)]
    pub attributes: Patch<GatewayInferenceInputVectorStoreFileAttributes>,
    #[serde(rename = "score", default)]
    pub score: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputFileSearchToolCallResultsItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["file_id", "text", "filename", "attributes", "score"];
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
        if !self.file_id.is_unset() {
            map.serialize_entry("file_id", &self.file_id)?;
        }
        if !self.text.is_unset() {
            map.serialize_entry("text", &self.text)?;
        }
        if !self.filename.is_unset() {
            map.serialize_entry("filename", &self.filename)?;
        }
        if !self.attributes.is_unset() {
            map.serialize_entry("attributes", &self.attributes)?;
        }
        if !self.score.is_unset() {
            map.serialize_entry("score", &self.score)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputFileSearchToolCallResultsItem {
    pub fn builder() -> GatewayInferenceInputFileSearchToolCallResultsItemBuilder {
        GatewayInferenceInputFileSearchToolCallResultsItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003692";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputFileSearchToolCallResultsItemBuilder {
    file_id: Optional<String>,
    text: Optional<String>,
    filename: Optional<String>,
    attributes: Patch<GatewayInferenceInputVectorStoreFileAttributes>,
    score: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputFileSearchToolCallResultsItemBuilder {
    pub fn file_id(mut self, value: Optional<String>) -> Self {
        self.file_id = value;
        self
    }
    pub fn text(mut self, value: Optional<String>) -> Self {
        self.text = value;
        self
    }
    pub fn filename(mut self, value: Optional<String>) -> Self {
        self.filename = value;
        self
    }
    pub fn attributes(
        mut self,
        value: Patch<GatewayInferenceInputVectorStoreFileAttributes>,
    ) -> Self {
        self.attributes = value;
        self
    }
    pub fn score(mut self, value: Optional<FiniteNumber>) -> Self {
        self.score = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputFileSearchToolCallResultsItem> {
        Ok(GatewayInferenceInputFileSearchToolCallResultsItem {
            file_id: self.file_id,
            text: self.text,
            filename: self.filename,
            attributes: self.attributes,
            score: self.score,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputFileSearchToolCallResultsItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputFileSearchToolCallResultsItem::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputFileSearchToolCallResultsItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFileSearchToolCallResultsItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputFileSearchToolCallResultsItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFileSearchToolCallResultsItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003681`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputFileSearchToolCallStatus {
    InProgress,
    Searching,
    Completed,
    Incomplete,
    Failed,
    Unknown(String),
}
impl GatewayInferenceInputFileSearchToolCallStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::InProgress => "in_progress",
            Self::Searching => "searching",
            Self::Completed => "completed",
            Self::Incomplete => "incomplete",
            Self::Failed => "failed",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputFileSearchToolCallStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputFileSearchToolCallStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "in_progress" => Self::InProgress,
            "searching" => Self::Searching,
            "completed" => Self::Completed,
            "incomplete" => Self::Incomplete,
            "failed" => Self::Failed,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputFileSearchToolCallStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFileSearchToolCallStatus([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003680`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputFileSearchToolCallType {
    FileSearchCall,
}
impl GatewayInferenceInputFileSearchToolCallType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::FileSearchCall => "file_search_call",
        }
    }
}
impl Serialize for GatewayInferenceInputFileSearchToolCallType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputFileSearchToolCallType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "file_search_call" => Ok(Self::FileSearchCall),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputFileSearchToolCallType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFileSearchToolCallType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003457`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputFileSearchToolFilters {
    Variant1(GatewayInferenceInputComparisonFilter),
    Variant2(GatewayInferenceInputCompoundFilter),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputFileSearchToolFilters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFileSearchToolFilters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003484`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputFileSearchToolRankingOptions {
    #[serde(rename = "ranker", default)]
    pub ranker: Optional<GatewayInferenceInputFileSearchToolRankingOptionsRanker>,
    #[serde(rename = "score_threshold", default)]
    pub score_threshold: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputFileSearchToolRankingOptions {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["ranker", "score_threshold"];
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
        if !self.ranker.is_unset() {
            map.serialize_entry("ranker", &self.ranker)?;
        }
        if !self.score_threshold.is_unset() {
            map.serialize_entry("score_threshold", &self.score_threshold)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputFileSearchToolRankingOptions {
    pub fn builder() -> GatewayInferenceInputFileSearchToolRankingOptionsBuilder {
        GatewayInferenceInputFileSearchToolRankingOptionsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003484";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputFileSearchToolRankingOptionsBuilder {
    ranker: Optional<GatewayInferenceInputFileSearchToolRankingOptionsRanker>,
    score_threshold: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputFileSearchToolRankingOptionsBuilder {
    pub fn ranker(
        mut self,
        value: Optional<GatewayInferenceInputFileSearchToolRankingOptionsRanker>,
    ) -> Self {
        self.ranker = value;
        self
    }
    pub fn score_threshold(mut self, value: Optional<FiniteNumber>) -> Self {
        self.score_threshold = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputFileSearchToolRankingOptions> {
        Ok(GatewayInferenceInputFileSearchToolRankingOptions {
            ranker: self.ranker,
            score_threshold: self.score_threshold,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputFileSearchToolRankingOptions> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputFileSearchToolRankingOptions::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputFileSearchToolRankingOptionsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFileSearchToolRankingOptionsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputFileSearchToolRankingOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFileSearchToolRankingOptions([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003487`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputFileSearchToolRankingOptionsRanker {
    Auto,
    Default20241115,
    Unknown(String),
}
impl GatewayInferenceInputFileSearchToolRankingOptionsRanker {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Auto => "auto",
            Self::Default20241115 => "default-2024-11-15",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputFileSearchToolRankingOptionsRanker {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputFileSearchToolRankingOptionsRanker {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "auto" => Self::Auto,
            "default-2024-11-15" => Self::Default20241115,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputFileSearchToolRankingOptionsRanker {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFileSearchToolRankingOptionsRanker([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003451`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputFileSearchToolType {
    FileSearch,
}
impl GatewayInferenceInputFileSearchToolType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::FileSearch => "file_search",
        }
    }
}
impl Serialize for GatewayInferenceInputFileSearchToolType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputFileSearchToolType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "file_search" => Ok(Self::FileSearch),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputFileSearchToolType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFileSearchToolType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005320`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputFileType {
    InputFile,
}
impl GatewayInferenceInputFileType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::InputFile => "input_file",
        }
    }
}
impl Serialize for GatewayInferenceInputFileType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputFileType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "input_file" => Ok(Self::InputFile),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputFileType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFileType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002433`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputFunctionObject {
    #[serde(rename = "description", default)]
    pub description: Optional<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "parameters", default)]
    pub parameters: Optional<GatewayInferenceInputFunctionParameters>,
    #[serde(rename = "strict", default)]
    pub strict: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputFunctionObject {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["description", "name", "parameters", "strict"];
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
        map.serialize_entry("name", &self.name)?;
        if !self.parameters.is_unset() {
            map.serialize_entry("parameters", &self.parameters)?;
        }
        if !self.strict.is_unset() {
            map.serialize_entry("strict", &self.strict)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputFunctionObject {
    pub fn builder() -> GatewayInferenceInputFunctionObjectBuilder {
        GatewayInferenceInputFunctionObjectBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002433";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputFunctionObjectBuilder {
    description: Optional<String>,
    name: Option<String>,
    parameters: Optional<GatewayInferenceInputFunctionParameters>,
    strict: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputFunctionObjectBuilder {
    pub fn description(mut self, value: Optional<String>) -> Self {
        self.description = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn parameters(mut self, value: Optional<GatewayInferenceInputFunctionParameters>) -> Self {
        self.parameters = value;
        self
    }
    pub fn strict(mut self, value: Patch<bool>) -> Self {
        self.strict = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputFunctionObject> {
        Ok(GatewayInferenceInputFunctionObject {
            description: self.description,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            parameters: self.parameters,
            strict: self.strict,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputFunctionObject> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputFunctionObject::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputFunctionObjectBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFunctionObjectBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputFunctionObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFunctionObject([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002440`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceInputFunctionParameters(
    Intersection<GatewayInferenceInputFunctionParametersLeft, GatewayJsonObject>,
);
impl GatewayInferenceInputFunctionParameters {
    pub fn new(
        left: GatewayInferenceInputFunctionParametersLeft,
        right: GatewayJsonObject,
    ) -> crate::Result<Self> {
        Intersection::new(left, right).map(Self)
    }
    pub fn left(&self) -> &GatewayInferenceInputFunctionParametersLeft {
        self.0.left()
    }
    pub fn right(&self) -> &GatewayJsonObject {
        self.0.right()
    }
}
impl fmt::Debug for GatewayInferenceInputFunctionParameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFunctionParameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002442`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputFunctionParametersLeft {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputFunctionParametersLeft {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputFunctionParametersLeft {
    pub fn builder() -> GatewayInferenceInputFunctionParametersLeftBuilder {
        GatewayInferenceInputFunctionParametersLeftBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002442";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputFunctionParametersLeftBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputFunctionParametersLeftBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputFunctionParametersLeft> {
        Ok(GatewayInferenceInputFunctionParametersLeft {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputFunctionParametersLeft> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputFunctionParametersLeft::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputFunctionParametersLeftBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFunctionParametersLeftBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputFunctionParametersLeft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFunctionParametersLeft([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003492`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputFunctionTool {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputFunctionToolType,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "parameters")]
    pub parameters: GatewayInferenceInputFunctionToolParameters,
    #[serde(rename = "strict")]
    pub strict: bool,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputFunctionTool {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "name", "description", "parameters", "strict"];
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
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("name", &self.name)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        map.serialize_entry("parameters", &self.parameters)?;
        map.serialize_entry("strict", &self.strict)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputFunctionTool {
    pub fn builder() -> GatewayInferenceInputFunctionToolBuilder {
        GatewayInferenceInputFunctionToolBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003492";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputFunctionToolBuilder {
    r#type: Option<GatewayInferenceInputFunctionToolType>,
    name: Option<String>,
    description: Patch<String>,
    parameters: Option<GatewayInferenceInputFunctionToolParameters>,
    strict: Option<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputFunctionToolBuilder {
    pub fn r#type(mut self, value: GatewayInferenceInputFunctionToolType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn parameters(mut self, value: GatewayInferenceInputFunctionToolParameters) -> Self {
        self.parameters = Some(value);
        self
    }
    pub fn strict(mut self, value: bool) -> Self {
        self.strict = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputFunctionTool> {
        Ok(GatewayInferenceInputFunctionTool {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            parameters: self
                .parameters
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            strict: self
                .strict
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputFunctionTool> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputFunctionTool::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputFunctionToolBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFunctionToolBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputFunctionTool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFunctionTool([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003823`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputFunctionToolCall {
    #[serde(rename = "id", default)]
    pub id: Optional<String>,
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputFunctionToolCallType,
    #[serde(rename = "call_id")]
    pub call_id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "arguments")]
    pub arguments: String,
    #[serde(rename = "status", default)]
    pub status: Optional<GatewayInferenceInputFunctionToolCallStatus>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputFunctionToolCall {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "type", "call_id", "name", "arguments", "status"];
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
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("call_id", &self.call_id)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("arguments", &self.arguments)?;
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputFunctionToolCall {
    pub fn builder() -> GatewayInferenceInputFunctionToolCallBuilder {
        GatewayInferenceInputFunctionToolCallBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003823";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputFunctionToolCallBuilder {
    id: Optional<String>,
    r#type: Option<GatewayInferenceInputFunctionToolCallType>,
    call_id: Option<String>,
    name: Option<String>,
    arguments: Option<String>,
    status: Optional<GatewayInferenceInputFunctionToolCallStatus>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputFunctionToolCallBuilder {
    pub fn id(mut self, value: Optional<String>) -> Self {
        self.id = value;
        self
    }
    pub fn r#type(mut self, value: GatewayInferenceInputFunctionToolCallType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn call_id(mut self, value: String) -> Self {
        self.call_id = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn arguments(mut self, value: String) -> Self {
        self.arguments = Some(value);
        self
    }
    pub fn status(mut self, value: Optional<GatewayInferenceInputFunctionToolCallStatus>) -> Self {
        self.status = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputFunctionToolCall> {
        Ok(GatewayInferenceInputFunctionToolCall {
            id: self.id,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            call_id: self
                .call_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            arguments: self
                .arguments
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self.status,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputFunctionToolCall> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputFunctionToolCall::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputFunctionToolCallBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFunctionToolCallBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputFunctionToolCall {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFunctionToolCall([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003837`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputFunctionToolCallOutput {
    #[serde(rename = "id", default)]
    pub id: Optional<String>,
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputFunctionToolCallOutputType,
    #[serde(rename = "call_id")]
    pub call_id: String,
    #[serde(rename = "output")]
    pub output: String,
    #[serde(rename = "status", default)]
    pub status: Optional<GatewayInferenceInputFunctionToolCallOutputStatus>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputFunctionToolCallOutput {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "type", "call_id", "output", "status"];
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
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("call_id", &self.call_id)?;
        map.serialize_entry("output", &self.output)?;
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputFunctionToolCallOutput {
    pub fn builder() -> GatewayInferenceInputFunctionToolCallOutputBuilder {
        GatewayInferenceInputFunctionToolCallOutputBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003837";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputFunctionToolCallOutputBuilder {
    id: Optional<String>,
    r#type: Option<GatewayInferenceInputFunctionToolCallOutputType>,
    call_id: Option<String>,
    output: Option<String>,
    status: Optional<GatewayInferenceInputFunctionToolCallOutputStatus>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputFunctionToolCallOutputBuilder {
    pub fn id(mut self, value: Optional<String>) -> Self {
        self.id = value;
        self
    }
    pub fn r#type(mut self, value: GatewayInferenceInputFunctionToolCallOutputType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn call_id(mut self, value: String) -> Self {
        self.call_id = Some(value);
        self
    }
    pub fn output(mut self, value: String) -> Self {
        self.output = Some(value);
        self
    }
    pub fn status(
        mut self,
        value: Optional<GatewayInferenceInputFunctionToolCallOutputStatus>,
    ) -> Self {
        self.status = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputFunctionToolCallOutput> {
        Ok(GatewayInferenceInputFunctionToolCallOutput {
            id: self.id,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            call_id: self
                .call_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            output: self
                .output
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self.status,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputFunctionToolCallOutput> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputFunctionToolCallOutput::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputFunctionToolCallOutputBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFunctionToolCallOutputBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputFunctionToolCallOutput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFunctionToolCallOutput([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003846`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputFunctionToolCallOutputStatus {
    InProgress,
    Completed,
    Incomplete,
    Unknown(String),
}
impl GatewayInferenceInputFunctionToolCallOutputStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::InProgress => "in_progress",
            Self::Completed => "completed",
            Self::Incomplete => "incomplete",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputFunctionToolCallOutputStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputFunctionToolCallOutputStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "in_progress" => Self::InProgress,
            "completed" => Self::Completed,
            "incomplete" => Self::Incomplete,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputFunctionToolCallOutputStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFunctionToolCallOutputStatus([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003842`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputFunctionToolCallOutputType {
    FunctionCallOutput,
}
impl GatewayInferenceInputFunctionToolCallOutputType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::FunctionCallOutput => "function_call_output",
        }
    }
}
impl Serialize for GatewayInferenceInputFunctionToolCallOutputType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputFunctionToolCallOutputType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "function_call_output" => Ok(Self::FunctionCallOutput),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputFunctionToolCallOutputType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFunctionToolCallOutputType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003833`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputFunctionToolCallStatus {
    InProgress,
    Completed,
    Incomplete,
    Unknown(String),
}
impl GatewayInferenceInputFunctionToolCallStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::InProgress => "in_progress",
            Self::Completed => "completed",
            Self::Incomplete => "incomplete",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputFunctionToolCallStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputFunctionToolCallStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "in_progress" => Self::InProgress,
            "completed" => Self::Completed,
            "incomplete" => Self::Incomplete,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputFunctionToolCallStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFunctionToolCallStatus([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003828`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputFunctionToolCallType {
    FunctionCall,
}
impl GatewayInferenceInputFunctionToolCallType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::FunctionCall => "function_call",
        }
    }
}
impl Serialize for GatewayInferenceInputFunctionToolCallType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputFunctionToolCallType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "function_call" => Ok(Self::FunctionCall),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputFunctionToolCallType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFunctionToolCallType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003500`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceInputFunctionToolParameters(
    Intersection<GatewayInferenceInputFunctionToolParametersLeft, GatewayJsonObject>,
);
impl GatewayInferenceInputFunctionToolParameters {
    pub fn new(
        left: GatewayInferenceInputFunctionToolParametersLeft,
        right: GatewayJsonObject,
    ) -> crate::Result<Self> {
        Intersection::new(left, right).map(Self)
    }
    pub fn left(&self) -> &GatewayInferenceInputFunctionToolParametersLeft {
        self.0.left()
    }
    pub fn right(&self) -> &GatewayJsonObject {
        self.0.right()
    }
}
impl fmt::Debug for GatewayInferenceInputFunctionToolParameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFunctionToolParameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003501`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputFunctionToolParametersLeft {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputFunctionToolParametersLeft {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputFunctionToolParametersLeft {
    pub fn builder() -> GatewayInferenceInputFunctionToolParametersLeftBuilder {
        GatewayInferenceInputFunctionToolParametersLeftBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003501";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputFunctionToolParametersLeftBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputFunctionToolParametersLeftBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputFunctionToolParametersLeft> {
        Ok(GatewayInferenceInputFunctionToolParametersLeft {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputFunctionToolParametersLeft> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputFunctionToolParametersLeft::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputFunctionToolParametersLeftBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFunctionToolParametersLeftBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputFunctionToolParametersLeft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFunctionToolParametersLeft([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003495`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputFunctionToolType {
    Function,
}
impl GatewayInferenceInputFunctionToolType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Function => "function",
        }
    }
}
impl Serialize for GatewayInferenceInputFunctionToolType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputFunctionToolType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "function" => Ok(Self::Function),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputFunctionToolType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputFunctionToolType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005883`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputGetLogQuery {
    Variant1(GatewayInferenceInputGetLogQueryVariant1),
    Variant2(GatewayInferenceInputGetLogQueryVariant2),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputGetLogQuery {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputGetLogQuery([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005885`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputGetLogQueryVariant1 {
    #[serde(rename = "path_format", default)]
    pub path_format: Optional<GatewayInferenceInputGetLogQueryVariant1PathFormat>,
    #[serde(rename = "created_at", default)]
    pub created_at: Optional<String>,
    #[serde(rename = "type", default)]
    pub r#type: Optional<GatewayInferenceInputGetLogQueryVariant1Type>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputGetLogQueryVariant1 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["path_format", "created_at", "type"];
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
        if !self.path_format.is_unset() {
            map.serialize_entry("path_format", &self.path_format)?;
        }
        if !self.created_at.is_unset() {
            map.serialize_entry("created_at", &self.created_at)?;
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
impl GatewayInferenceInputGetLogQueryVariant1 {
    pub fn builder() -> GatewayInferenceInputGetLogQueryVariant1Builder {
        GatewayInferenceInputGetLogQueryVariant1Builder::default()
    }
    pub const SCHEMA: &'static str = "s005885";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputGetLogQueryVariant1Builder {
    path_format: Optional<GatewayInferenceInputGetLogQueryVariant1PathFormat>,
    created_at: Optional<String>,
    r#type: Optional<GatewayInferenceInputGetLogQueryVariant1Type>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputGetLogQueryVariant1Builder {
    pub fn path_format(
        mut self,
        value: Optional<GatewayInferenceInputGetLogQueryVariant1PathFormat>,
    ) -> Self {
        self.path_format = value;
        self
    }
    pub fn created_at(mut self, value: Optional<String>) -> Self {
        self.created_at = value;
        self
    }
    pub fn r#type(mut self, value: Optional<GatewayInferenceInputGetLogQueryVariant1Type>) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputGetLogQueryVariant1> {
        Ok(GatewayInferenceInputGetLogQueryVariant1 {
            path_format: self.path_format,
            created_at: self.created_at,
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputGetLogQueryVariant1> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputGetLogQueryVariant1::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputGetLogQueryVariant1Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputGetLogQueryVariant1Builder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputGetLogQueryVariant1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputGetLogQueryVariant1([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005888`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputGetLogQueryVariant1PathFormat {
    V1,
}
impl GatewayInferenceInputGetLogQueryVariant1PathFormat {
    pub fn as_str(&self) -> &str {
        match self {
            Self::V1 => "v1",
        }
    }
}
impl Serialize for GatewayInferenceInputGetLogQueryVariant1PathFormat {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputGetLogQueryVariant1PathFormat {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "v1" => Ok(Self::V1),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputGetLogQueryVariant1PathFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputGetLogQueryVariant1PathFormat([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005892`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputGetLogQueryVariant1Type {
    Hooks,
}
impl GatewayInferenceInputGetLogQueryVariant1Type {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Hooks => "hooks",
        }
    }
}
impl Serialize for GatewayInferenceInputGetLogQueryVariant1Type {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputGetLogQueryVariant1Type {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "hooks" => Ok(Self::Hooks),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputGetLogQueryVariant1Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputGetLogQueryVariant1Type([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005893`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputGetLogQueryVariant2 {
    #[serde(rename = "path_format")]
    pub path_format: GatewayInferenceInputGetLogQueryVariant2PathFormat,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "type", default)]
    pub r#type: Optional<GatewayInferenceInputGetLogQueryVariant2Type>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputGetLogQueryVariant2 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["path_format", "created_at", "type"];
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
        map.serialize_entry("path_format", &self.path_format)?;
        map.serialize_entry("created_at", &self.created_at)?;
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputGetLogQueryVariant2 {
    pub fn builder() -> GatewayInferenceInputGetLogQueryVariant2Builder {
        GatewayInferenceInputGetLogQueryVariant2Builder::default()
    }
    pub const SCHEMA: &'static str = "s005893";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputGetLogQueryVariant2Builder {
    path_format: Option<GatewayInferenceInputGetLogQueryVariant2PathFormat>,
    created_at: Option<String>,
    r#type: Optional<GatewayInferenceInputGetLogQueryVariant2Type>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputGetLogQueryVariant2Builder {
    pub fn path_format(
        mut self,
        value: GatewayInferenceInputGetLogQueryVariant2PathFormat,
    ) -> Self {
        self.path_format = Some(value);
        self
    }
    pub fn created_at(mut self, value: String) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn r#type(mut self, value: Optional<GatewayInferenceInputGetLogQueryVariant2Type>) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputGetLogQueryVariant2> {
        Ok(GatewayInferenceInputGetLogQueryVariant2 {
            path_format: self
                .path_format
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputGetLogQueryVariant2> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputGetLogQueryVariant2::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputGetLogQueryVariant2Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputGetLogQueryVariant2Builder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputGetLogQueryVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputGetLogQueryVariant2([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005895`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputGetLogQueryVariant2PathFormat {
    V2,
}
impl GatewayInferenceInputGetLogQueryVariant2PathFormat {
    pub fn as_str(&self) -> &str {
        match self {
            Self::V2 => "v2",
        }
    }
}
impl Serialize for GatewayInferenceInputGetLogQueryVariant2PathFormat {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputGetLogQueryVariant2PathFormat {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "v2" => Ok(Self::V2),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputGetLogQueryVariant2PathFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputGetLogQueryVariant2PathFormat([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005898`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputGetLogQueryVariant2Type {
    Hooks,
}
impl GatewayInferenceInputGetLogQueryVariant2Type {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Hooks => "hooks",
        }
    }
}
impl Serialize for GatewayInferenceInputGetLogQueryVariant2Type {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputGetLogQueryVariant2Type {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "hooks" => Ok(Self::Hooks),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputGetLogQueryVariant2Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputGetLogQueryVariant2Type([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005255`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputGetResponseQuery {
    #[serde(rename = "include", default)]
    pub include: Optional<Vec<GatewayInferenceInputIncludable>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputGetResponseQuery {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["include"];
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
        if !self.include.is_unset() {
            map.serialize_entry("include", &self.include)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputGetResponseQuery {
    pub fn builder() -> GatewayInferenceInputGetResponseQueryBuilder {
        GatewayInferenceInputGetResponseQueryBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005255";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputGetResponseQueryBuilder {
    include: Optional<Vec<GatewayInferenceInputIncludable>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputGetResponseQueryBuilder {
    pub fn include(mut self, value: Optional<Vec<GatewayInferenceInputIncludable>>) -> Self {
        self.include = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputGetResponseQuery> {
        Ok(GatewayInferenceInputGetResponseQuery {
            include: self.include,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputGetResponseQuery> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputGetResponseQuery::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputGetResponseQueryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputGetResponseQueryBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputGetResponseQuery {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputGetResponseQuery([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005303`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputImage {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputImageType,
    #[serde(rename = "image_url", default)]
    pub image_url: Patch<String>,
    #[serde(rename = "file_id", default)]
    pub file_id: Patch<String>,
    #[serde(rename = "detail")]
    pub detail: GatewayInferenceInputImageDetail,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputImage {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "image_url", "file_id", "detail"];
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
        map.serialize_entry("type", &self.r#type)?;
        if !self.image_url.is_unset() {
            map.serialize_entry("image_url", &self.image_url)?;
        }
        if !self.file_id.is_unset() {
            map.serialize_entry("file_id", &self.file_id)?;
        }
        map.serialize_entry("detail", &self.detail)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputImage {
    pub fn builder() -> GatewayInferenceInputImageBuilder {
        GatewayInferenceInputImageBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005303";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputImageBuilder {
    r#type: Option<GatewayInferenceInputImageType>,
    image_url: Patch<String>,
    file_id: Patch<String>,
    detail: Option<GatewayInferenceInputImageDetail>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputImageBuilder {
    pub fn r#type(mut self, value: GatewayInferenceInputImageType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn image_url(mut self, value: Patch<String>) -> Self {
        self.image_url = value;
        self
    }
    pub fn file_id(mut self, value: Patch<String>) -> Self {
        self.file_id = value;
        self
    }
    pub fn detail(mut self, value: GatewayInferenceInputImageDetail) -> Self {
        self.detail = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputImage> {
        Ok(GatewayInferenceInputImage {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            image_url: self.image_url,
            file_id: self.file_id,
            detail: self
                .detail
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputImage> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputImage::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputImageBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputImageBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputImage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputImage([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005313`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputImageDetail {
    High,
    Low,
    Auto,
    Unknown(String),
}
impl GatewayInferenceInputImageDetail {
    pub fn as_str(&self) -> &str {
        match self {
            Self::High => "high",
            Self::Low => "low",
            Self::Auto => "auto",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputImageDetail {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputImageDetail {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "high" => Self::High,
            "low" => Self::Low,
            "auto" => Self::Auto,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputImageDetail {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputImageDetail([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005306`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputImageType {
    InputImage,
}
impl GatewayInferenceInputImageType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::InputImage => "input_image",
        }
    }
}
impl Serialize for GatewayInferenceInputImageType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputImageType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "input_image" => Ok(Self::InputImage),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputImageType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputImageType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003873`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputIncludable {
    FileSearchCallResults,
    MessageInputImageImageUrl,
    ComputerCallOutputOutputImageUrl,
    Unknown(String),
}
impl GatewayInferenceInputIncludable {
    pub fn as_str(&self) -> &str {
        match self {
            Self::FileSearchCallResults => "file_search_call.results",
            Self::MessageInputImageImageUrl => "message.input_image.image_url",
            Self::ComputerCallOutputOutputImageUrl => "computer_call_output.output.image_url",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputIncludable {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputIncludable {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "file_search_call.results" => Self::FileSearchCallResults,
            "message.input_image.image_url" => Self::MessageInputImageImageUrl,
            "computer_call_output.output.image_url" => Self::ComputerCallOutputOutputImageUrl,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputIncludable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputIncludable([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003581`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputInputContent {
    Variant1(GatewayInferenceInputInputText),
    Variant2(GatewayInferenceInputInputImage),
    Variant3(GatewayInferenceInputInputFile),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputInputContent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputInputContent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003602`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputInputFile {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputInputFileType,
    #[serde(rename = "file_id", default)]
    pub file_id: Optional<String>,
    #[serde(rename = "filename", default)]
    pub filename: Optional<String>,
    #[serde(rename = "file_data", default)]
    pub file_data: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputInputFile {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "file_id", "filename", "file_data"];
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
        map.serialize_entry("type", &self.r#type)?;
        if !self.file_id.is_unset() {
            map.serialize_entry("file_id", &self.file_id)?;
        }
        if !self.filename.is_unset() {
            map.serialize_entry("filename", &self.filename)?;
        }
        if !self.file_data.is_unset() {
            map.serialize_entry("file_data", &self.file_data)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputInputFile {
    pub fn builder() -> GatewayInferenceInputInputFileBuilder {
        GatewayInferenceInputInputFileBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003602";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputInputFileBuilder {
    r#type: Option<GatewayInferenceInputInputFileType>,
    file_id: Optional<String>,
    filename: Optional<String>,
    file_data: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputInputFileBuilder {
    pub fn r#type(mut self, value: GatewayInferenceInputInputFileType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn file_id(mut self, value: Optional<String>) -> Self {
        self.file_id = value;
        self
    }
    pub fn filename(mut self, value: Optional<String>) -> Self {
        self.filename = value;
        self
    }
    pub fn file_data(mut self, value: Optional<String>) -> Self {
        self.file_data = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputInputFile> {
        Ok(GatewayInferenceInputInputFile {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            file_id: self.file_id,
            filename: self.filename,
            file_data: self.file_data,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputInputFile> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputInputFile::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputInputFileBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputInputFileBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputInputFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputInputFile([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003605`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputInputFileType {
    InputFile,
}
impl GatewayInferenceInputInputFileType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::InputFile => "input_file",
        }
    }
}
impl Serialize for GatewayInferenceInputInputFileType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputInputFileType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "input_file" => Ok(Self::InputFile),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputInputFileType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputInputFileType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003588`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputInputImage {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputInputImageType,
    #[serde(rename = "image_url", default)]
    pub image_url: Patch<String>,
    #[serde(rename = "file_id", default)]
    pub file_id: Patch<String>,
    #[serde(rename = "detail")]
    pub detail: GatewayInferenceInputInputImageDetail,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputInputImage {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "image_url", "file_id", "detail"];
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
        map.serialize_entry("type", &self.r#type)?;
        if !self.image_url.is_unset() {
            map.serialize_entry("image_url", &self.image_url)?;
        }
        if !self.file_id.is_unset() {
            map.serialize_entry("file_id", &self.file_id)?;
        }
        map.serialize_entry("detail", &self.detail)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputInputImage {
    pub fn builder() -> GatewayInferenceInputInputImageBuilder {
        GatewayInferenceInputInputImageBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003588";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputInputImageBuilder {
    r#type: Option<GatewayInferenceInputInputImageType>,
    image_url: Patch<String>,
    file_id: Patch<String>,
    detail: Option<GatewayInferenceInputInputImageDetail>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputInputImageBuilder {
    pub fn r#type(mut self, value: GatewayInferenceInputInputImageType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn image_url(mut self, value: Patch<String>) -> Self {
        self.image_url = value;
        self
    }
    pub fn file_id(mut self, value: Patch<String>) -> Self {
        self.file_id = value;
        self
    }
    pub fn detail(mut self, value: GatewayInferenceInputInputImageDetail) -> Self {
        self.detail = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputInputImage> {
        Ok(GatewayInferenceInputInputImage {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            image_url: self.image_url,
            file_id: self.file_id,
            detail: self
                .detail
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputInputImage> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputInputImage::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputInputImageBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputInputImageBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputInputImage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputInputImage([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003598`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputInputImageDetail {
    High,
    Low,
    Auto,
    Unknown(String),
}
impl GatewayInferenceInputInputImageDetail {
    pub fn as_str(&self) -> &str {
        match self {
            Self::High => "high",
            Self::Low => "low",
            Self::Auto => "auto",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputInputImageDetail {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputInputImageDetail {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "high" => Self::High,
            "low" => Self::Low,
            "auto" => Self::Auto,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputInputImageDetail {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputInputImageDetail([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003591`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputInputImageType {
    InputImage,
}
impl GatewayInferenceInputInputImageType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::InputImage => "input_image",
        }
    }
}
impl Serialize for GatewayInferenceInputInputImageType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputInputImageType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "input_image" => Ok(Self::InputImage),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputInputImageType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputInputImageType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003567`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputInputItem {
    Variant1(GatewayInferenceInputEasyInputMessage),
    Variant2(GatewayInferenceInputItem),
    Variant3(GatewayInferenceInputItemReference),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputInputItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputInputItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003616`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputInputMessage {
    #[serde(rename = "type", default)]
    pub r#type: Optional<GatewayInferenceInputInputMessageType>,
    #[serde(rename = "role")]
    pub role: GatewayInferenceInputInputMessageRole,
    #[serde(rename = "status", default)]
    pub status: Optional<GatewayInferenceInputInputMessageStatus>,
    #[serde(rename = "content")]
    pub content: GatewayInferenceInputInputMessageContentList,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputInputMessage {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "role", "status", "content"];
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
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        map.serialize_entry("role", &self.role)?;
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        map.serialize_entry("content", &self.content)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputInputMessage {
    pub fn builder() -> GatewayInferenceInputInputMessageBuilder {
        GatewayInferenceInputInputMessageBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003616";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputInputMessageBuilder {
    r#type: Optional<GatewayInferenceInputInputMessageType>,
    role: Option<GatewayInferenceInputInputMessageRole>,
    status: Optional<GatewayInferenceInputInputMessageStatus>,
    content: Option<GatewayInferenceInputInputMessageContentList>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputInputMessageBuilder {
    pub fn r#type(mut self, value: Optional<GatewayInferenceInputInputMessageType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn role(mut self, value: GatewayInferenceInputInputMessageRole) -> Self {
        self.role = Some(value);
        self
    }
    pub fn status(mut self, value: Optional<GatewayInferenceInputInputMessageStatus>) -> Self {
        self.status = value;
        self
    }
    pub fn content(mut self, value: GatewayInferenceInputInputMessageContentList) -> Self {
        self.content = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputInputMessage> {
        Ok(GatewayInferenceInputInputMessage {
            r#type: self.r#type,
            role: self
                .role
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self.status,
            content: self
                .content
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputInputMessage> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputInputMessage::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputInputMessageBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputInputMessageBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputInputMessage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputInputMessage([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003579`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceInputInputMessageContentList(
    Sequence<GatewayInferenceInputInputContent>,
);
impl GatewayInferenceInputInputMessageContentList {
    pub fn new(value: Sequence<GatewayInferenceInputInputContent>) -> Self {
        Self(value)
    }
    pub fn as_inner(&self) -> &Sequence<GatewayInferenceInputInputContent> {
        &self.0
    }
    pub fn into_inner(self) -> Sequence<GatewayInferenceInputInputContent> {
        self.0
    }
}
impl fmt::Debug for GatewayInferenceInputInputMessageContentList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputInputMessageContentList([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003621`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputInputMessageRole {
    User,
    System,
    Developer,
    Unknown(String),
}
impl GatewayInferenceInputInputMessageRole {
    pub fn as_str(&self) -> &str {
        match self {
            Self::User => "user",
            Self::System => "system",
            Self::Developer => "developer",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputInputMessageRole {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputInputMessageRole {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "user" => Self::User,
            "system" => Self::System,
            "developer" => Self::Developer,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputInputMessageRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputInputMessageRole([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003626`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputInputMessageStatus {
    InProgress,
    Completed,
    Incomplete,
    Unknown(String),
}
impl GatewayInferenceInputInputMessageStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::InProgress => "in_progress",
            Self::Completed => "completed",
            Self::Incomplete => "incomplete",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputInputMessageStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputInputMessageStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "in_progress" => Self::InProgress,
            "completed" => Self::Completed,
            "incomplete" => Self::Incomplete,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputInputMessageStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputInputMessageStatus([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003620`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputInputMessageType {
    Message,
}
impl GatewayInferenceInputInputMessageType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Message => "message",
        }
    }
}
impl Serialize for GatewayInferenceInputInputMessageType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputInputMessageType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "message" => Ok(Self::Message),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputInputMessageType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputInputMessageType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003583`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputInputText {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputInputTextType,
    #[serde(rename = "text")]
    pub text: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputInputText {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "text"];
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
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("text", &self.text)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputInputText {
    pub fn builder() -> GatewayInferenceInputInputTextBuilder {
        GatewayInferenceInputInputTextBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003583";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputInputTextBuilder {
    r#type: Option<GatewayInferenceInputInputTextType>,
    text: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputInputTextBuilder {
    pub fn r#type(mut self, value: GatewayInferenceInputInputTextType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn text(mut self, value: String) -> Self {
        self.text = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputInputText> {
        Ok(GatewayInferenceInputInputText {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            text: self
                .text
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputInputText> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputInputText::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputInputTextBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputInputTextBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputInputText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputInputText([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003586`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputInputTextType {
    InputText,
}
impl GatewayInferenceInputInputTextType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::InputText => "input_text",
        }
    }
}
impl Serialize for GatewayInferenceInputInputTextType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputInputTextType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "input_text" => Ok(Self::InputText),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputInputTextType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputInputTextType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003614`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputItem {
    Variant1(GatewayInferenceInputInputMessage),
    Variant2(GatewayInferenceInputOutputMessage),
    Variant3(GatewayInferenceInputFileSearchToolCall),
    Variant4(GatewayInferenceInputComputerToolCall),
    Variant5(GatewayInferenceInputComputerToolCallOutput),
    Variant6(GatewayInferenceInputWebSearchToolCall),
    Variant7(GatewayInferenceInputFunctionToolCall),
    Variant8(GatewayInferenceInputFunctionToolCallOutput),
    Variant9(GatewayInferenceInputReasoningItem),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003865`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputItemReference {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputItemReferenceType,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputItemReference {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "type"];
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
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("type", &self.r#type)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputItemReference {
    pub fn builder() -> GatewayInferenceInputItemReferenceBuilder {
        GatewayInferenceInputItemReferenceBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003865";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputItemReferenceBuilder {
    id: Option<String>,
    r#type: Option<GatewayInferenceInputItemReferenceType>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputItemReferenceBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn r#type(mut self, value: GatewayInferenceInputItemReferenceType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputItemReference> {
        Ok(GatewayInferenceInputItemReference {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputItemReference> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputItemReference::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputItemReferenceBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputItemReferenceBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputItemReference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputItemReference([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003869`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputItemReferenceType {
    ItemReference,
}
impl GatewayInferenceInputItemReferenceType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ItemReference => "item_reference",
        }
    }
}
impl Serialize for GatewayInferenceInputItemReferenceType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputItemReferenceType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "item_reference" => Ok(Self::ItemReference),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputItemReferenceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputItemReferenceType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003747`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputKeyPress {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputKeyPressType,
    #[serde(rename = "keys")]
    pub keys: Vec<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputKeyPress {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "keys"];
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
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("keys", &self.keys)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputKeyPress {
    pub fn builder() -> GatewayInferenceInputKeyPressBuilder {
        GatewayInferenceInputKeyPressBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003747";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputKeyPressBuilder {
    r#type: Option<GatewayInferenceInputKeyPressType>,
    keys: Option<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputKeyPressBuilder {
    pub fn r#type(mut self, value: GatewayInferenceInputKeyPressType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn keys(mut self, value: Vec<String>) -> Self {
        self.keys = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputKeyPress> {
        Ok(GatewayInferenceInputKeyPress {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            keys: self
                .keys
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputKeyPress> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputKeyPress::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputKeyPressBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputKeyPressBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputKeyPress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputKeyPress([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003750`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputKeyPressType {
    Keypress,
}
impl GatewayInferenceInputKeyPressType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Keypress => "keypress",
        }
    }
}
impl Serialize for GatewayInferenceInputKeyPressType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputKeyPressType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "keypress" => Ok(Self::Keypress),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputKeyPressType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputKeyPressType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005795`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputListBatchesQuery {
    #[serde(rename = "after", default)]
    pub after: Optional<String>,
    #[serde(rename = "limit", default)]
    pub limit: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputListBatchesQuery {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["after", "limit"];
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
        if !self.after.is_unset() {
            map.serialize_entry("after", &self.after)?;
        }
        if !self.limit.is_unset() {
            map.serialize_entry("limit", &self.limit)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputListBatchesQuery {
    pub fn builder() -> GatewayInferenceInputListBatchesQueryBuilder {
        GatewayInferenceInputListBatchesQueryBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005795";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputListBatchesQueryBuilder {
    after: Optional<String>,
    limit: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputListBatchesQueryBuilder {
    pub fn after(mut self, value: Optional<String>) -> Self {
        self.after = value;
        self
    }
    pub fn limit(mut self, value: Optional<FiniteNumber>) -> Self {
        self.limit = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputListBatchesQuery> {
        Ok(GatewayInferenceInputListBatchesQuery {
            after: self.after,
            limit: self.limit,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputListBatchesQuery> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputListBatchesQuery::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputListBatchesQueryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputListBatchesQueryBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputListBatchesQuery {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputListBatchesQuery([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005592`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputListFilesInVectorStoreBatchQuery {
    #[serde(rename = "limit", default)]
    pub limit: Optional<FiniteNumber>,
    #[serde(rename = "order", default)]
    pub order: Optional<GatewayInferenceInputListFilesInVectorStoreBatchQueryOrder>,
    #[serde(rename = "after", default)]
    pub after: Optional<String>,
    #[serde(rename = "before", default)]
    pub before: Optional<String>,
    #[serde(rename = "filter", default)]
    pub filter: Optional<GatewayInferenceInputListFilesInVectorStoreBatchQueryFilter>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputListFilesInVectorStoreBatchQuery {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["limit", "order", "after", "before", "filter"];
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
        if !self.limit.is_unset() {
            map.serialize_entry("limit", &self.limit)?;
        }
        if !self.order.is_unset() {
            map.serialize_entry("order", &self.order)?;
        }
        if !self.after.is_unset() {
            map.serialize_entry("after", &self.after)?;
        }
        if !self.before.is_unset() {
            map.serialize_entry("before", &self.before)?;
        }
        if !self.filter.is_unset() {
            map.serialize_entry("filter", &self.filter)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputListFilesInVectorStoreBatchQuery {
    pub fn builder() -> GatewayInferenceInputListFilesInVectorStoreBatchQueryBuilder {
        GatewayInferenceInputListFilesInVectorStoreBatchQueryBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005592";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputListFilesInVectorStoreBatchQueryBuilder {
    limit: Optional<FiniteNumber>,
    order: Optional<GatewayInferenceInputListFilesInVectorStoreBatchQueryOrder>,
    after: Optional<String>,
    before: Optional<String>,
    filter: Optional<GatewayInferenceInputListFilesInVectorStoreBatchQueryFilter>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputListFilesInVectorStoreBatchQueryBuilder {
    pub fn limit(mut self, value: Optional<FiniteNumber>) -> Self {
        self.limit = value;
        self
    }
    pub fn order(
        mut self,
        value: Optional<GatewayInferenceInputListFilesInVectorStoreBatchQueryOrder>,
    ) -> Self {
        self.order = value;
        self
    }
    pub fn after(mut self, value: Optional<String>) -> Self {
        self.after = value;
        self
    }
    pub fn before(mut self, value: Optional<String>) -> Self {
        self.before = value;
        self
    }
    pub fn filter(
        mut self,
        value: Optional<GatewayInferenceInputListFilesInVectorStoreBatchQueryFilter>,
    ) -> Self {
        self.filter = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputListFilesInVectorStoreBatchQuery> {
        Ok(GatewayInferenceInputListFilesInVectorStoreBatchQuery {
            limit: self.limit,
            order: self.order,
            after: self.after,
            before: self.before,
            filter: self.filter,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputListFilesInVectorStoreBatchQuery> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputListFilesInVectorStoreBatchQuery::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputListFilesInVectorStoreBatchQueryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputListFilesInVectorStoreBatchQueryBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputListFilesInVectorStoreBatchQuery {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputListFilesInVectorStoreBatchQuery([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005606`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputListFilesInVectorStoreBatchQueryFilter {
    InProgress,
    Completed,
    Failed,
    Cancelled,
    Unknown(String),
}
impl GatewayInferenceInputListFilesInVectorStoreBatchQueryFilter {
    pub fn as_str(&self) -> &str {
        match self {
            Self::InProgress => "in_progress",
            Self::Completed => "completed",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputListFilesInVectorStoreBatchQueryFilter {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputListFilesInVectorStoreBatchQueryFilter {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "in_progress" => Self::InProgress,
            "completed" => Self::Completed,
            "failed" => Self::Failed,
            "cancelled" => Self::Cancelled,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputListFilesInVectorStoreBatchQueryFilter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputListFilesInVectorStoreBatchQueryFilter([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005598`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputListFilesInVectorStoreBatchQueryOrder {
    Asc,
    Desc,
    Unknown(String),
}
impl GatewayInferenceInputListFilesInVectorStoreBatchQueryOrder {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Asc => "asc",
            Self::Desc => "desc",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputListFilesInVectorStoreBatchQueryOrder {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputListFilesInVectorStoreBatchQueryOrder {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "asc" => Self::Asc,
            "desc" => Self::Desc,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputListFilesInVectorStoreBatchQueryOrder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputListFilesInVectorStoreBatchQueryOrder([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004861`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputListFilesQuery {
    #[serde(rename = "purpose", default)]
    pub purpose: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputListFilesQuery {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["purpose"];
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
        if !self.purpose.is_unset() {
            map.serialize_entry("purpose", &self.purpose)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputListFilesQuery {
    pub fn builder() -> GatewayInferenceInputListFilesQueryBuilder {
        GatewayInferenceInputListFilesQueryBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004861";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputListFilesQueryBuilder {
    purpose: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputListFilesQueryBuilder {
    pub fn purpose(mut self, value: Optional<String>) -> Self {
        self.purpose = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputListFilesQuery> {
        Ok(GatewayInferenceInputListFilesQuery {
            purpose: self.purpose,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputListFilesQuery> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputListFilesQuery::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputListFilesQueryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputListFilesQueryBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputListFilesQuery {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputListFilesQuery([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005102`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputListFineTuningEventsQuery {
    #[serde(rename = "after", default)]
    pub after: Optional<String>,
    #[serde(rename = "limit", default)]
    pub limit: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputListFineTuningEventsQuery {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["after", "limit"];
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
        if !self.after.is_unset() {
            map.serialize_entry("after", &self.after)?;
        }
        if !self.limit.is_unset() {
            map.serialize_entry("limit", &self.limit)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputListFineTuningEventsQuery {
    pub fn builder() -> GatewayInferenceInputListFineTuningEventsQueryBuilder {
        GatewayInferenceInputListFineTuningEventsQueryBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005102";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputListFineTuningEventsQueryBuilder {
    after: Optional<String>,
    limit: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputListFineTuningEventsQueryBuilder {
    pub fn after(mut self, value: Optional<String>) -> Self {
        self.after = value;
        self
    }
    pub fn limit(mut self, value: Optional<FiniteNumber>) -> Self {
        self.limit = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputListFineTuningEventsQuery> {
        Ok(GatewayInferenceInputListFineTuningEventsQuery {
            after: self.after,
            limit: self.limit,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputListFineTuningEventsQuery> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputListFineTuningEventsQuery::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputListFineTuningEventsQueryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputListFineTuningEventsQueryBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputListFineTuningEventsQuery {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputListFineTuningEventsQuery([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005125`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputListFineTuningJobCheckpointsQuery {
    #[serde(rename = "after", default)]
    pub after: Optional<String>,
    #[serde(rename = "limit", default)]
    pub limit: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputListFineTuningJobCheckpointsQuery {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["after", "limit"];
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
        if !self.after.is_unset() {
            map.serialize_entry("after", &self.after)?;
        }
        if !self.limit.is_unset() {
            map.serialize_entry("limit", &self.limit)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputListFineTuningJobCheckpointsQuery {
    pub fn builder() -> GatewayInferenceInputListFineTuningJobCheckpointsQueryBuilder {
        GatewayInferenceInputListFineTuningJobCheckpointsQueryBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005125";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputListFineTuningJobCheckpointsQueryBuilder {
    after: Optional<String>,
    limit: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputListFineTuningJobCheckpointsQueryBuilder {
    pub fn after(mut self, value: Optional<String>) -> Self {
        self.after = value;
        self
    }
    pub fn limit(mut self, value: Optional<FiniteNumber>) -> Self {
        self.limit = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputListFineTuningJobCheckpointsQuery> {
        Ok(GatewayInferenceInputListFineTuningJobCheckpointsQuery {
            after: self.after,
            limit: self.limit,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputListFineTuningJobCheckpointsQuery> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputListFineTuningJobCheckpointsQuery::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputListFineTuningJobCheckpointsQueryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputListFineTuningJobCheckpointsQueryBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputListFineTuningJobCheckpointsQuery {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputListFineTuningJobCheckpointsQuery([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005260`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputListInputItemsQuery {
    #[serde(rename = "limit", default)]
    pub limit: Optional<FiniteNumber>,
    #[serde(rename = "order", default)]
    pub order: Optional<GatewayInferenceInputListInputItemsQueryOrder>,
    #[serde(rename = "after", default)]
    pub after: Optional<String>,
    #[serde(rename = "before", default)]
    pub before: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputListInputItemsQuery {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["limit", "order", "after", "before"];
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
        if !self.limit.is_unset() {
            map.serialize_entry("limit", &self.limit)?;
        }
        if !self.order.is_unset() {
            map.serialize_entry("order", &self.order)?;
        }
        if !self.after.is_unset() {
            map.serialize_entry("after", &self.after)?;
        }
        if !self.before.is_unset() {
            map.serialize_entry("before", &self.before)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputListInputItemsQuery {
    pub fn builder() -> GatewayInferenceInputListInputItemsQueryBuilder {
        GatewayInferenceInputListInputItemsQueryBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005260";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputListInputItemsQueryBuilder {
    limit: Optional<FiniteNumber>,
    order: Optional<GatewayInferenceInputListInputItemsQueryOrder>,
    after: Optional<String>,
    before: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputListInputItemsQueryBuilder {
    pub fn limit(mut self, value: Optional<FiniteNumber>) -> Self {
        self.limit = value;
        self
    }
    pub fn order(mut self, value: Optional<GatewayInferenceInputListInputItemsQueryOrder>) -> Self {
        self.order = value;
        self
    }
    pub fn after(mut self, value: Optional<String>) -> Self {
        self.after = value;
        self
    }
    pub fn before(mut self, value: Optional<String>) -> Self {
        self.before = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputListInputItemsQuery> {
        Ok(GatewayInferenceInputListInputItemsQuery {
            limit: self.limit,
            order: self.order,
            after: self.after,
            before: self.before,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputListInputItemsQuery> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputListInputItemsQuery::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputListInputItemsQueryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputListInputItemsQueryBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputListInputItemsQuery {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputListInputItemsQuery([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005266`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputListInputItemsQueryOrder {
    Asc,
    Desc,
    Unknown(String),
}
impl GatewayInferenceInputListInputItemsQueryOrder {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Asc => "asc",
            Self::Desc => "desc",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputListInputItemsQueryOrder {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputListInputItemsQueryOrder {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "asc" => Self::Asc,
            "desc" => Self::Desc,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputListInputItemsQueryOrder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputListInputItemsQueryOrder([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005169`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputListModelsQuery {
    #[serde(rename = "ai_service", default)]
    pub ai_service: Optional<String>,
    #[serde(rename = "provider", default)]
    pub provider: Optional<String>,
    #[serde(rename = "limit", default)]
    pub limit: Optional<FiniteNumber>,
    #[serde(rename = "offset", default)]
    pub offset: Optional<FiniteNumber>,
    #[serde(rename = "sort", default)]
    pub sort: Optional<GatewayInferenceInputListModelsQuerySort>,
    #[serde(rename = "order", default)]
    pub order: Optional<GatewayInferenceInputListModelsQueryOrder>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputListModelsQuery {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["ai_service", "provider", "limit", "offset", "sort", "order"];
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
        if !self.ai_service.is_unset() {
            map.serialize_entry("ai_service", &self.ai_service)?;
        }
        if !self.provider.is_unset() {
            map.serialize_entry("provider", &self.provider)?;
        }
        if !self.limit.is_unset() {
            map.serialize_entry("limit", &self.limit)?;
        }
        if !self.offset.is_unset() {
            map.serialize_entry("offset", &self.offset)?;
        }
        if !self.sort.is_unset() {
            map.serialize_entry("sort", &self.sort)?;
        }
        if !self.order.is_unset() {
            map.serialize_entry("order", &self.order)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputListModelsQuery {
    pub fn builder() -> GatewayInferenceInputListModelsQueryBuilder {
        GatewayInferenceInputListModelsQueryBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005169";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputListModelsQueryBuilder {
    ai_service: Optional<String>,
    provider: Optional<String>,
    limit: Optional<FiniteNumber>,
    offset: Optional<FiniteNumber>,
    sort: Optional<GatewayInferenceInputListModelsQuerySort>,
    order: Optional<GatewayInferenceInputListModelsQueryOrder>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputListModelsQueryBuilder {
    pub fn ai_service(mut self, value: Optional<String>) -> Self {
        self.ai_service = value;
        self
    }
    pub fn provider(mut self, value: Optional<String>) -> Self {
        self.provider = value;
        self
    }
    pub fn limit(mut self, value: Optional<FiniteNumber>) -> Self {
        self.limit = value;
        self
    }
    pub fn offset(mut self, value: Optional<FiniteNumber>) -> Self {
        self.offset = value;
        self
    }
    pub fn sort(mut self, value: Optional<GatewayInferenceInputListModelsQuerySort>) -> Self {
        self.sort = value;
        self
    }
    pub fn order(mut self, value: Optional<GatewayInferenceInputListModelsQueryOrder>) -> Self {
        self.order = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputListModelsQuery> {
        Ok(GatewayInferenceInputListModelsQuery {
            ai_service: self.ai_service,
            provider: self.provider,
            limit: self.limit,
            offset: self.offset,
            sort: self.sort,
            order: self.order,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputListModelsQuery> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputListModelsQuery::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputListModelsQueryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputListModelsQueryBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputListModelsQuery {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputListModelsQuery([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005186`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputListModelsQueryOrder {
    Asc,
    Desc,
    Unknown(String),
}
impl GatewayInferenceInputListModelsQueryOrder {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Asc => "asc",
            Self::Desc => "desc",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputListModelsQueryOrder {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputListModelsQueryOrder {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "asc" => Self::Asc,
            "desc" => Self::Desc,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputListModelsQueryOrder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputListModelsQueryOrder([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005181`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputListModelsQuerySort {
    Name,
    Provider,
    AiService,
    Unknown(String),
}
impl GatewayInferenceInputListModelsQuerySort {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Name => "name",
            Self::Provider => "provider",
            Self::AiService => "ai_service",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputListModelsQuerySort {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputListModelsQuerySort {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "name" => Self::Name,
            "provider" => Self::Provider,
            "ai_service" => Self::AiService,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputListModelsQuerySort {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputListModelsQuerySort([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005089`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputListPaginatedFineTuningJobsQuery {
    #[serde(rename = "after", default)]
    pub after: Optional<String>,
    #[serde(rename = "limit", default)]
    pub limit: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputListPaginatedFineTuningJobsQuery {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["after", "limit"];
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
        if !self.after.is_unset() {
            map.serialize_entry("after", &self.after)?;
        }
        if !self.limit.is_unset() {
            map.serialize_entry("limit", &self.limit)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputListPaginatedFineTuningJobsQuery {
    pub fn builder() -> GatewayInferenceInputListPaginatedFineTuningJobsQueryBuilder {
        GatewayInferenceInputListPaginatedFineTuningJobsQueryBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005089";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputListPaginatedFineTuningJobsQueryBuilder {
    after: Optional<String>,
    limit: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputListPaginatedFineTuningJobsQueryBuilder {
    pub fn after(mut self, value: Optional<String>) -> Self {
        self.after = value;
        self
    }
    pub fn limit(mut self, value: Optional<FiniteNumber>) -> Self {
        self.limit = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputListPaginatedFineTuningJobsQuery> {
        Ok(GatewayInferenceInputListPaginatedFineTuningJobsQuery {
            after: self.after,
            limit: self.limit,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputListPaginatedFineTuningJobsQuery> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputListPaginatedFineTuningJobsQuery::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputListPaginatedFineTuningJobsQueryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputListPaginatedFineTuningJobsQueryBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputListPaginatedFineTuningJobsQuery {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputListPaginatedFineTuningJobsQuery([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005484`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputListVectorStoreFilesQuery {
    #[serde(rename = "limit", default)]
    pub limit: Optional<FiniteNumber>,
    #[serde(rename = "order", default)]
    pub order: Optional<GatewayInferenceInputListVectorStoreFilesQueryOrder>,
    #[serde(rename = "after", default)]
    pub after: Optional<String>,
    #[serde(rename = "before", default)]
    pub before: Optional<String>,
    #[serde(rename = "filter", default)]
    pub filter: Optional<GatewayInferenceInputListVectorStoreFilesQueryFilter>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputListVectorStoreFilesQuery {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["limit", "order", "after", "before", "filter"];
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
        if !self.limit.is_unset() {
            map.serialize_entry("limit", &self.limit)?;
        }
        if !self.order.is_unset() {
            map.serialize_entry("order", &self.order)?;
        }
        if !self.after.is_unset() {
            map.serialize_entry("after", &self.after)?;
        }
        if !self.before.is_unset() {
            map.serialize_entry("before", &self.before)?;
        }
        if !self.filter.is_unset() {
            map.serialize_entry("filter", &self.filter)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputListVectorStoreFilesQuery {
    pub fn builder() -> GatewayInferenceInputListVectorStoreFilesQueryBuilder {
        GatewayInferenceInputListVectorStoreFilesQueryBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005484";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputListVectorStoreFilesQueryBuilder {
    limit: Optional<FiniteNumber>,
    order: Optional<GatewayInferenceInputListVectorStoreFilesQueryOrder>,
    after: Optional<String>,
    before: Optional<String>,
    filter: Optional<GatewayInferenceInputListVectorStoreFilesQueryFilter>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputListVectorStoreFilesQueryBuilder {
    pub fn limit(mut self, value: Optional<FiniteNumber>) -> Self {
        self.limit = value;
        self
    }
    pub fn order(
        mut self,
        value: Optional<GatewayInferenceInputListVectorStoreFilesQueryOrder>,
    ) -> Self {
        self.order = value;
        self
    }
    pub fn after(mut self, value: Optional<String>) -> Self {
        self.after = value;
        self
    }
    pub fn before(mut self, value: Optional<String>) -> Self {
        self.before = value;
        self
    }
    pub fn filter(
        mut self,
        value: Optional<GatewayInferenceInputListVectorStoreFilesQueryFilter>,
    ) -> Self {
        self.filter = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputListVectorStoreFilesQuery> {
        Ok(GatewayInferenceInputListVectorStoreFilesQuery {
            limit: self.limit,
            order: self.order,
            after: self.after,
            before: self.before,
            filter: self.filter,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputListVectorStoreFilesQuery> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputListVectorStoreFilesQuery::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputListVectorStoreFilesQueryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputListVectorStoreFilesQueryBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputListVectorStoreFilesQuery {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputListVectorStoreFilesQuery([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005498`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputListVectorStoreFilesQueryFilter {
    InProgress,
    Completed,
    Failed,
    Cancelled,
    Unknown(String),
}
impl GatewayInferenceInputListVectorStoreFilesQueryFilter {
    pub fn as_str(&self) -> &str {
        match self {
            Self::InProgress => "in_progress",
            Self::Completed => "completed",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputListVectorStoreFilesQueryFilter {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputListVectorStoreFilesQueryFilter {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "in_progress" => Self::InProgress,
            "completed" => Self::Completed,
            "failed" => Self::Failed,
            "cancelled" => Self::Cancelled,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputListVectorStoreFilesQueryFilter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputListVectorStoreFilesQueryFilter([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005490`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputListVectorStoreFilesQueryOrder {
    Asc,
    Desc,
    Unknown(String),
}
impl GatewayInferenceInputListVectorStoreFilesQueryOrder {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Asc => "asc",
            Self::Desc => "desc",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputListVectorStoreFilesQueryOrder {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputListVectorStoreFilesQueryOrder {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "asc" => Self::Asc,
            "desc" => Self::Desc,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputListVectorStoreFilesQueryOrder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputListVectorStoreFilesQueryOrder([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005377`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputListVectorStoresQuery {
    #[serde(rename = "limit", default)]
    pub limit: Optional<FiniteNumber>,
    #[serde(rename = "order", default)]
    pub order: Optional<GatewayInferenceInputListVectorStoresQueryOrder>,
    #[serde(rename = "after", default)]
    pub after: Optional<String>,
    #[serde(rename = "before", default)]
    pub before: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputListVectorStoresQuery {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["limit", "order", "after", "before"];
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
        if !self.limit.is_unset() {
            map.serialize_entry("limit", &self.limit)?;
        }
        if !self.order.is_unset() {
            map.serialize_entry("order", &self.order)?;
        }
        if !self.after.is_unset() {
            map.serialize_entry("after", &self.after)?;
        }
        if !self.before.is_unset() {
            map.serialize_entry("before", &self.before)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputListVectorStoresQuery {
    pub fn builder() -> GatewayInferenceInputListVectorStoresQueryBuilder {
        GatewayInferenceInputListVectorStoresQueryBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005377";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputListVectorStoresQueryBuilder {
    limit: Optional<FiniteNumber>,
    order: Optional<GatewayInferenceInputListVectorStoresQueryOrder>,
    after: Optional<String>,
    before: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputListVectorStoresQueryBuilder {
    pub fn limit(mut self, value: Optional<FiniteNumber>) -> Self {
        self.limit = value;
        self
    }
    pub fn order(
        mut self,
        value: Optional<GatewayInferenceInputListVectorStoresQueryOrder>,
    ) -> Self {
        self.order = value;
        self
    }
    pub fn after(mut self, value: Optional<String>) -> Self {
        self.after = value;
        self
    }
    pub fn before(mut self, value: Optional<String>) -> Self {
        self.before = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputListVectorStoresQuery> {
        Ok(GatewayInferenceInputListVectorStoresQuery {
            limit: self.limit,
            order: self.order,
            after: self.after,
            before: self.before,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputListVectorStoresQuery> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputListVectorStoresQuery::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputListVectorStoresQueryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputListVectorStoresQueryBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputListVectorStoresQuery {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputListVectorStoresQuery([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005383`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputListVectorStoresQueryOrder {
    Asc,
    Desc,
    Unknown(String),
}
impl GatewayInferenceInputListVectorStoresQueryOrder {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Asc => "asc",
            Self::Desc => "desc",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputListVectorStoresQueryOrder {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputListVectorStoresQueryOrder {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "asc" => Self::Asc,
            "desc" => Self::Desc,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputListVectorStoresQueryOrder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputListVectorStoresQueryOrder([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005294`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceInputMessageContentList(Sequence<GatewayInferenceInputContent>);
impl GatewayInferenceInputMessageContentList {
    pub fn new(value: Sequence<GatewayInferenceInputContent>) -> Self {
        Self(value)
    }
    pub fn as_inner(&self) -> &Sequence<GatewayInferenceInputContent> {
        &self.0
    }
    pub fn into_inner(self) -> Sequence<GatewayInferenceInputContent> {
        self.0
    }
}
impl fmt::Debug for GatewayInferenceInputMessageContentList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputMessageContentList([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005280`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputMessageResource {
    #[serde(rename = "type", default)]
    pub r#type: Optional<GatewayInferenceInputMessageResourceType>,
    #[serde(rename = "role")]
    pub role: GatewayInferenceInputMessageResourceRole,
    #[serde(rename = "status", default)]
    pub status: Optional<GatewayInferenceInputMessageResourceStatus>,
    #[serde(rename = "content")]
    pub content: GatewayInferenceInputMessageContentList,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputMessageResource {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "role", "status", "content", "id"];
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
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        map.serialize_entry("role", &self.role)?;
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        map.serialize_entry("content", &self.content)?;
        map.serialize_entry("id", &self.id)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputMessageResource {
    pub fn builder() -> GatewayInferenceInputMessageResourceBuilder {
        GatewayInferenceInputMessageResourceBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005280";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputMessageResourceBuilder {
    r#type: Optional<GatewayInferenceInputMessageResourceType>,
    role: Option<GatewayInferenceInputMessageResourceRole>,
    status: Optional<GatewayInferenceInputMessageResourceStatus>,
    content: Option<GatewayInferenceInputMessageContentList>,
    id: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputMessageResourceBuilder {
    pub fn r#type(mut self, value: Optional<GatewayInferenceInputMessageResourceType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn role(mut self, value: GatewayInferenceInputMessageResourceRole) -> Self {
        self.role = Some(value);
        self
    }
    pub fn status(mut self, value: Optional<GatewayInferenceInputMessageResourceStatus>) -> Self {
        self.status = value;
        self
    }
    pub fn content(mut self, value: GatewayInferenceInputMessageContentList) -> Self {
        self.content = Some(value);
        self
    }
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputMessageResource> {
        Ok(GatewayInferenceInputMessageResource {
            r#type: self.r#type,
            role: self
                .role
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self.status,
            content: self
                .content
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputMessageResource> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputMessageResource::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputMessageResourceBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputMessageResourceBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputMessageResource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputMessageResource([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005285`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputMessageResourceRole {
    User,
    System,
    Developer,
    Unknown(String),
}
impl GatewayInferenceInputMessageResourceRole {
    pub fn as_str(&self) -> &str {
        match self {
            Self::User => "user",
            Self::System => "system",
            Self::Developer => "developer",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputMessageResourceRole {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputMessageResourceRole {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "user" => Self::User,
            "system" => Self::System,
            "developer" => Self::Developer,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputMessageResourceRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputMessageResourceRole([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005290`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputMessageResourceStatus {
    InProgress,
    Completed,
    Incomplete,
    Unknown(String),
}
impl GatewayInferenceInputMessageResourceStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::InProgress => "in_progress",
            Self::Completed => "completed",
            Self::Incomplete => "incomplete",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputMessageResourceStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputMessageResourceStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "in_progress" => Self::InProgress,
            "completed" => Self::Completed,
            "incomplete" => Self::Incomplete,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputMessageResourceStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputMessageResourceStatus([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005284`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputMessageResourceType {
    Message,
}
impl GatewayInferenceInputMessageResourceType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Message => "message",
        }
    }
}
impl Serialize for GatewayInferenceInputMessageResourceType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputMessageResourceType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "message" => Ok(Self::Message),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputMessageResourceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputMessageResourceType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003386`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceInputMetadata(Nullable<GatewayInferenceInputMetadataValueValue>);
impl GatewayInferenceInputMetadata {
    pub fn new(value: Nullable<GatewayInferenceInputMetadataValueValue>) -> Self {
        Self(value)
    }
    pub fn as_inner(&self) -> &Nullable<GatewayInferenceInputMetadataValueValue> {
        &self.0
    }
    pub fn into_inner(self) -> Nullable<GatewayInferenceInputMetadataValueValue> {
        self.0
    }
}
impl fmt::Debug for GatewayInferenceInputMetadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputMetadata([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003388`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceInputMetadataValueValue(
    Intersection<GatewayInferenceInputMetadataValueValueLeft, GatewayJsonObject>,
);
impl GatewayInferenceInputMetadataValueValue {
    pub fn new(
        left: GatewayInferenceInputMetadataValueValueLeft,
        right: GatewayJsonObject,
    ) -> crate::Result<Self> {
        Intersection::new(left, right).map(Self)
    }
    pub fn left(&self) -> &GatewayInferenceInputMetadataValueValueLeft {
        self.0.left()
    }
    pub fn right(&self) -> &GatewayJsonObject {
        self.0.right()
    }
}
impl fmt::Debug for GatewayInferenceInputMetadataValueValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputMetadataValueValue([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003389`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputMetadataValueValueLeft {
    #[serde(flatten)]
    pub extensions: Extensions<OpenValue<String>>,
}
impl Serialize for GatewayInferenceInputMetadataValueValueLeft {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputMetadataValueValueLeft {
    pub fn builder() -> GatewayInferenceInputMetadataValueValueLeftBuilder {
        GatewayInferenceInputMetadataValueValueLeftBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003389";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputMetadataValueValueLeftBuilder {
    extensions: Extensions<OpenValue<String>>,
}
impl GatewayInferenceInputMetadataValueValueLeftBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: OpenValue<String>) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputMetadataValueValueLeft> {
        Ok(GatewayInferenceInputMetadataValueValueLeft {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputMetadataValueValueLeft> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputMetadataValueValueLeft::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputMetadataValueValueLeftBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputMetadataValueValueLeftBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputMetadataValueValueLeft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputMetadataValueValueLeft([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003402`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceInputModelIdsResponses(String);
impl GatewayInferenceInputModelIdsResponses {
    pub fn new(value: String) -> Self {
        Self(value)
    }
    pub fn as_inner(&self) -> &String {
        &self.0
    }
    pub fn into_inner(self) -> String {
        self.0
    }
}
impl fmt::Debug for GatewayInferenceInputModelIdsResponses {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputModelIdsResponses([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003753`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputMove {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputMoveType,
    #[serde(rename = "x")]
    pub x: FiniteNumber,
    #[serde(rename = "y")]
    pub y: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputMove {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "x", "y"];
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
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("x", &self.x)?;
        map.serialize_entry("y", &self.y)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputMove {
    pub fn builder() -> GatewayInferenceInputMoveBuilder {
        GatewayInferenceInputMoveBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003753";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputMoveBuilder {
    r#type: Option<GatewayInferenceInputMoveType>,
    x: Option<FiniteNumber>,
    y: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputMoveBuilder {
    pub fn r#type(mut self, value: GatewayInferenceInputMoveType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn x(mut self, value: FiniteNumber) -> Self {
        self.x = Some(value);
        self
    }
    pub fn y(mut self, value: FiniteNumber) -> Self {
        self.y = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputMove> {
        Ok(GatewayInferenceInputMove {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            x: self
                .x
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            y: self
                .y
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputMove> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputMove::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputMoveBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputMoveBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputMove {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputMove([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003756`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputMoveType {
    Move,
}
impl GatewayInferenceInputMoveType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Move => "move",
        }
    }
}
impl Serialize for GatewayInferenceInputMoveType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputMoveType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "move" => Ok(Self::Move),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputMoveType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputMoveType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005613`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputOpenAIBatchJob {
    #[serde(rename = "input_file_id")]
    pub input_file_id: String,
    #[serde(rename = "completion_window")]
    pub completion_window: GatewayInferenceInputOpenAIBatchJobCompletionWindow,
    #[serde(rename = "endpoint")]
    pub endpoint: GatewayInferenceInputOpenAIBatchJobEndpoint,
    #[serde(rename = "metadata", default)]
    pub metadata: Patch<GatewayInferenceInputOpenAIBatchJobMetadata>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputOpenAIBatchJob {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["input_file_id", "completion_window", "endpoint", "metadata"];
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
        map.serialize_entry("input_file_id", &self.input_file_id)?;
        map.serialize_entry("completion_window", &self.completion_window)?;
        map.serialize_entry("endpoint", &self.endpoint)?;
        if !self.metadata.is_unset() {
            map.serialize_entry("metadata", &self.metadata)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputOpenAIBatchJob {
    pub fn builder() -> GatewayInferenceInputOpenAIBatchJobBuilder {
        GatewayInferenceInputOpenAIBatchJobBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005613";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputOpenAIBatchJobBuilder {
    input_file_id: Option<String>,
    completion_window: Option<GatewayInferenceInputOpenAIBatchJobCompletionWindow>,
    endpoint: Option<GatewayInferenceInputOpenAIBatchJobEndpoint>,
    metadata: Patch<GatewayInferenceInputOpenAIBatchJobMetadata>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputOpenAIBatchJobBuilder {
    pub fn input_file_id(mut self, value: String) -> Self {
        self.input_file_id = Some(value);
        self
    }
    pub fn completion_window(
        mut self,
        value: GatewayInferenceInputOpenAIBatchJobCompletionWindow,
    ) -> Self {
        self.completion_window = Some(value);
        self
    }
    pub fn endpoint(mut self, value: GatewayInferenceInputOpenAIBatchJobEndpoint) -> Self {
        self.endpoint = Some(value);
        self
    }
    pub fn metadata(mut self, value: Patch<GatewayInferenceInputOpenAIBatchJobMetadata>) -> Self {
        self.metadata = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputOpenAIBatchJob> {
        Ok(GatewayInferenceInputOpenAIBatchJob {
            input_file_id: self
                .input_file_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            completion_window: self
                .completion_window
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            endpoint: self
                .endpoint
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            metadata: self.metadata,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputOpenAIBatchJob> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputOpenAIBatchJob::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputOpenAIBatchJobBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputOpenAIBatchJobBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputOpenAIBatchJob {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputOpenAIBatchJob([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005617`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputOpenAIBatchJobCompletionWindow {
    Immediate,
    Model24h,
    Unknown(String),
}
impl GatewayInferenceInputOpenAIBatchJobCompletionWindow {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Immediate => "immediate",
            Self::Model24h => "24h",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputOpenAIBatchJobCompletionWindow {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputOpenAIBatchJobCompletionWindow {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "immediate" => Self::Immediate,
            "24h" => Self::Model24h,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputOpenAIBatchJobCompletionWindow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputOpenAIBatchJobCompletionWindow([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005620`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputOpenAIBatchJobEndpoint {
    V1ChatCompletions,
    V1Completions,
    V1Embeddings,
    Unknown(String),
}
impl GatewayInferenceInputOpenAIBatchJobEndpoint {
    pub fn as_str(&self) -> &str {
        match self {
            Self::V1ChatCompletions => "/v1/chat/completions",
            Self::V1Completions => "/v1/completions",
            Self::V1Embeddings => "/v1/embeddings",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputOpenAIBatchJobEndpoint {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputOpenAIBatchJobEndpoint {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "/v1/chat/completions" => Self::V1ChatCompletions,
            "/v1/completions" => Self::V1Completions,
            "/v1/embeddings" => Self::V1Embeddings,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputOpenAIBatchJobEndpoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputOpenAIBatchJobEndpoint([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005626`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceInputOpenAIBatchJobMetadata(
    Intersection<GatewayInferenceInputOpenAIBatchJobMetadataLeft, GatewayJsonObject>,
);
impl GatewayInferenceInputOpenAIBatchJobMetadata {
    pub fn new(
        left: GatewayInferenceInputOpenAIBatchJobMetadataLeft,
        right: GatewayJsonObject,
    ) -> crate::Result<Self> {
        Intersection::new(left, right).map(Self)
    }
    pub fn left(&self) -> &GatewayInferenceInputOpenAIBatchJobMetadataLeft {
        self.0.left()
    }
    pub fn right(&self) -> &GatewayJsonObject {
        self.0.right()
    }
}
impl fmt::Debug for GatewayInferenceInputOpenAIBatchJobMetadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputOpenAIBatchJobMetadata([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005627`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputOpenAIBatchJobMetadataLeft {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputOpenAIBatchJobMetadataLeft {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputOpenAIBatchJobMetadataLeft {
    pub fn builder() -> GatewayInferenceInputOpenAIBatchJobMetadataLeftBuilder {
        GatewayInferenceInputOpenAIBatchJobMetadataLeftBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005627";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputOpenAIBatchJobMetadataLeftBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputOpenAIBatchJobMetadataLeftBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputOpenAIBatchJobMetadataLeft> {
        Ok(GatewayInferenceInputOpenAIBatchJobMetadataLeft {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputOpenAIBatchJobMetadataLeft> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputOpenAIBatchJobMetadataLeft::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputOpenAIBatchJobMetadataLeftBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputOpenAIBatchJobMetadataLeftBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputOpenAIBatchJobMetadataLeft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputOpenAIBatchJobMetadataLeft([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004912`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputOpenAIFinetuneJob {
    #[serde(rename = "model")]
    pub model: String,
    #[serde(rename = "training_file")]
    pub training_file: String,
    #[serde(rename = "validation_file", default)]
    pub validation_file: Optional<String>,
    #[serde(rename = "suffix")]
    pub suffix: String,
    #[serde(rename = "method")]
    pub method: GatewayInferenceInputOpenAIFinetuneJobMethod,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputOpenAIFinetuneJob {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "model",
            "training_file",
            "validation_file",
            "suffix",
            "method",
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
        map.serialize_entry("model", &self.model)?;
        map.serialize_entry("training_file", &self.training_file)?;
        if !self.validation_file.is_unset() {
            map.serialize_entry("validation_file", &self.validation_file)?;
        }
        map.serialize_entry("suffix", &self.suffix)?;
        map.serialize_entry("method", &self.method)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputOpenAIFinetuneJob {
    pub fn builder() -> GatewayInferenceInputOpenAIFinetuneJobBuilder {
        GatewayInferenceInputOpenAIFinetuneJobBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004912";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputOpenAIFinetuneJobBuilder {
    model: Option<String>,
    training_file: Option<String>,
    validation_file: Optional<String>,
    suffix: Option<String>,
    method: Option<GatewayInferenceInputOpenAIFinetuneJobMethod>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputOpenAIFinetuneJobBuilder {
    pub fn model(mut self, value: String) -> Self {
        self.model = Some(value);
        self
    }
    pub fn training_file(mut self, value: String) -> Self {
        self.training_file = Some(value);
        self
    }
    pub fn validation_file(mut self, value: Optional<String>) -> Self {
        self.validation_file = value;
        self
    }
    pub fn suffix(mut self, value: String) -> Self {
        self.suffix = Some(value);
        self
    }
    pub fn method(mut self, value: GatewayInferenceInputOpenAIFinetuneJobMethod) -> Self {
        self.method = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputOpenAIFinetuneJob> {
        Ok(GatewayInferenceInputOpenAIFinetuneJob {
            model: self
                .model
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            training_file: self
                .training_file
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            validation_file: self.validation_file,
            suffix: self
                .suffix
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            method: self
                .method
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputOpenAIFinetuneJob> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputOpenAIFinetuneJob::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputOpenAIFinetuneJobBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputOpenAIFinetuneJobBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputOpenAIFinetuneJob {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputOpenAIFinetuneJob([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004920`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputOpenAIFinetuneJobMethod {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputOpenAIFinetuneJobMethodType,
    #[serde(rename = "supervised", default)]
    pub supervised: Optional<GatewayInferenceInputOpenAIFinetuneJobMethodSupervised>,
    #[serde(rename = "dpo", default)]
    pub dpo: Optional<GatewayInferenceInputOpenAIFinetuneJobMethodDpo>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputOpenAIFinetuneJobMethod {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "supervised", "dpo"];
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
        map.serialize_entry("type", &self.r#type)?;
        if !self.supervised.is_unset() {
            map.serialize_entry("supervised", &self.supervised)?;
        }
        if !self.dpo.is_unset() {
            map.serialize_entry("dpo", &self.dpo)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputOpenAIFinetuneJobMethod {
    pub fn builder() -> GatewayInferenceInputOpenAIFinetuneJobMethodBuilder {
        GatewayInferenceInputOpenAIFinetuneJobMethodBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004920";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputOpenAIFinetuneJobMethodBuilder {
    r#type: Option<GatewayInferenceInputOpenAIFinetuneJobMethodType>,
    supervised: Optional<GatewayInferenceInputOpenAIFinetuneJobMethodSupervised>,
    dpo: Optional<GatewayInferenceInputOpenAIFinetuneJobMethodDpo>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputOpenAIFinetuneJobMethodBuilder {
    pub fn r#type(mut self, value: GatewayInferenceInputOpenAIFinetuneJobMethodType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn supervised(
        mut self,
        value: Optional<GatewayInferenceInputOpenAIFinetuneJobMethodSupervised>,
    ) -> Self {
        self.supervised = value;
        self
    }
    pub fn dpo(mut self, value: Optional<GatewayInferenceInputOpenAIFinetuneJobMethodDpo>) -> Self {
        self.dpo = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputOpenAIFinetuneJobMethod> {
        Ok(GatewayInferenceInputOpenAIFinetuneJobMethod {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            supervised: self.supervised,
            dpo: self.dpo,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputOpenAIFinetuneJobMethod> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputOpenAIFinetuneJobMethod::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputOpenAIFinetuneJobMethodBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputOpenAIFinetuneJobMethodBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputOpenAIFinetuneJobMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputOpenAIFinetuneJobMethod([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004934`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputOpenAIFinetuneJobMethodDpo {
    #[serde(rename = "hyperparameters")]
    pub hyperparameters: GatewayInferenceInputOpenAIFinetuneJobMethodDpoHyperparameters,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputOpenAIFinetuneJobMethodDpo {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["hyperparameters"];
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
        map.serialize_entry("hyperparameters", &self.hyperparameters)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputOpenAIFinetuneJobMethodDpo {
    pub fn builder() -> GatewayInferenceInputOpenAIFinetuneJobMethodDpoBuilder {
        GatewayInferenceInputOpenAIFinetuneJobMethodDpoBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004934";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputOpenAIFinetuneJobMethodDpoBuilder {
    hyperparameters: Option<GatewayInferenceInputOpenAIFinetuneJobMethodDpoHyperparameters>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputOpenAIFinetuneJobMethodDpoBuilder {
    pub fn hyperparameters(
        mut self,
        value: GatewayInferenceInputOpenAIFinetuneJobMethodDpoHyperparameters,
    ) -> Self {
        self.hyperparameters = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputOpenAIFinetuneJobMethodDpo> {
        Ok(GatewayInferenceInputOpenAIFinetuneJobMethodDpo {
            hyperparameters: self
                .hyperparameters
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputOpenAIFinetuneJobMethodDpo> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputOpenAIFinetuneJobMethodDpo::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputOpenAIFinetuneJobMethodDpoBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputOpenAIFinetuneJobMethodDpoBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputOpenAIFinetuneJobMethodDpo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputOpenAIFinetuneJobMethodDpo([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004936`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputOpenAIFinetuneJobMethodDpoHyperparameters {
    #[serde(rename = "n_epochs")]
    pub n_epochs: FiniteNumber,
    #[serde(rename = "learning_rate_multiplier")]
    pub learning_rate_multiplier: FiniteNumber,
    #[serde(rename = "batch_size")]
    pub batch_size: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputOpenAIFinetuneJobMethodDpoHyperparameters {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["n_epochs", "learning_rate_multiplier", "batch_size"];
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
        map.serialize_entry("n_epochs", &self.n_epochs)?;
        map.serialize_entry("learning_rate_multiplier", &self.learning_rate_multiplier)?;
        map.serialize_entry("batch_size", &self.batch_size)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputOpenAIFinetuneJobMethodDpoHyperparameters {
    pub fn builder() -> GatewayInferenceInputOpenAIFinetuneJobMethodDpoHyperparametersBuilder {
        GatewayInferenceInputOpenAIFinetuneJobMethodDpoHyperparametersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004936";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputOpenAIFinetuneJobMethodDpoHyperparametersBuilder {
    n_epochs: Option<FiniteNumber>,
    learning_rate_multiplier: Option<FiniteNumber>,
    batch_size: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputOpenAIFinetuneJobMethodDpoHyperparametersBuilder {
    pub fn n_epochs(mut self, value: FiniteNumber) -> Self {
        self.n_epochs = Some(value);
        self
    }
    pub fn learning_rate_multiplier(mut self, value: FiniteNumber) -> Self {
        self.learning_rate_multiplier = Some(value);
        self
    }
    pub fn batch_size(mut self, value: FiniteNumber) -> Self {
        self.batch_size = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceInputOpenAIFinetuneJobMethodDpoHyperparameters> {
        Ok(
            GatewayInferenceInputOpenAIFinetuneJobMethodDpoHyperparameters {
                n_epochs: self
                    .n_epochs
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                learning_rate_multiplier: self
                    .learning_rate_multiplier
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                batch_size: self
                    .batch_size
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputOpenAIFinetuneJobMethodDpoHyperparameters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputOpenAIFinetuneJobMethodDpoHyperparameters::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputOpenAIFinetuneJobMethodDpoHyperparametersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceInputOpenAIFinetuneJobMethodDpoHyperparametersBuilder([REDACTED])",
        )
    }
}
impl fmt::Debug for GatewayInferenceInputOpenAIFinetuneJobMethodDpoHyperparameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputOpenAIFinetuneJobMethodDpoHyperparameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004926`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputOpenAIFinetuneJobMethodSupervised {
    #[serde(rename = "hyperparameters")]
    pub hyperparameters: GatewayInferenceInputOpenAIFinetuneJobMethodSupervisedHyperparameters,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputOpenAIFinetuneJobMethodSupervised {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["hyperparameters"];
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
        map.serialize_entry("hyperparameters", &self.hyperparameters)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputOpenAIFinetuneJobMethodSupervised {
    pub fn builder() -> GatewayInferenceInputOpenAIFinetuneJobMethodSupervisedBuilder {
        GatewayInferenceInputOpenAIFinetuneJobMethodSupervisedBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004926";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputOpenAIFinetuneJobMethodSupervisedBuilder {
    hyperparameters: Option<GatewayInferenceInputOpenAIFinetuneJobMethodSupervisedHyperparameters>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputOpenAIFinetuneJobMethodSupervisedBuilder {
    pub fn hyperparameters(
        mut self,
        value: GatewayInferenceInputOpenAIFinetuneJobMethodSupervisedHyperparameters,
    ) -> Self {
        self.hyperparameters = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputOpenAIFinetuneJobMethodSupervised> {
        Ok(GatewayInferenceInputOpenAIFinetuneJobMethodSupervised {
            hyperparameters: self
                .hyperparameters
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputOpenAIFinetuneJobMethodSupervised> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputOpenAIFinetuneJobMethodSupervised::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputOpenAIFinetuneJobMethodSupervisedBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputOpenAIFinetuneJobMethodSupervisedBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputOpenAIFinetuneJobMethodSupervised {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputOpenAIFinetuneJobMethodSupervised([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004928`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputOpenAIFinetuneJobMethodSupervisedHyperparameters {
    #[serde(rename = "n_epochs")]
    pub n_epochs: FiniteNumber,
    #[serde(rename = "learning_rate_multiplier")]
    pub learning_rate_multiplier: FiniteNumber,
    #[serde(rename = "batch_size")]
    pub batch_size: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputOpenAIFinetuneJobMethodSupervisedHyperparameters {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["n_epochs", "learning_rate_multiplier", "batch_size"];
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
        map.serialize_entry("n_epochs", &self.n_epochs)?;
        map.serialize_entry("learning_rate_multiplier", &self.learning_rate_multiplier)?;
        map.serialize_entry("batch_size", &self.batch_size)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputOpenAIFinetuneJobMethodSupervisedHyperparameters {
    pub fn builder() -> GatewayInferenceInputOpenAIFinetuneJobMethodSupervisedHyperparametersBuilder
    {
        GatewayInferenceInputOpenAIFinetuneJobMethodSupervisedHyperparametersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004928";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputOpenAIFinetuneJobMethodSupervisedHyperparametersBuilder {
    n_epochs: Option<FiniteNumber>,
    learning_rate_multiplier: Option<FiniteNumber>,
    batch_size: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputOpenAIFinetuneJobMethodSupervisedHyperparametersBuilder {
    pub fn n_epochs(mut self, value: FiniteNumber) -> Self {
        self.n_epochs = Some(value);
        self
    }
    pub fn learning_rate_multiplier(mut self, value: FiniteNumber) -> Self {
        self.learning_rate_multiplier = Some(value);
        self
    }
    pub fn batch_size(mut self, value: FiniteNumber) -> Self {
        self.batch_size = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceInputOpenAIFinetuneJobMethodSupervisedHyperparameters> {
        Ok(
            GatewayInferenceInputOpenAIFinetuneJobMethodSupervisedHyperparameters {
                n_epochs: self
                    .n_epochs
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                learning_rate_multiplier: self
                    .learning_rate_multiplier
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                batch_size: self
                    .batch_size
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputOpenAIFinetuneJobMethodSupervisedHyperparameters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputOpenAIFinetuneJobMethodSupervisedHyperparameters::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputOpenAIFinetuneJobMethodSupervisedHyperparametersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputOpenAIFinetuneJobMethodSupervisedHyperparametersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputOpenAIFinetuneJobMethodSupervisedHyperparameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceInputOpenAIFinetuneJobMethodSupervisedHyperparameters([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s004922`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputOpenAIFinetuneJobMethodType {
    Supervised,
    Dpo,
    Unknown(String),
}
impl GatewayInferenceInputOpenAIFinetuneJobMethodType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Supervised => "supervised",
            Self::Dpo => "dpo",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputOpenAIFinetuneJobMethodType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputOpenAIFinetuneJobMethodType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "supervised" => Self::Supervised,
            "dpo" => Self::Dpo,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputOpenAIFinetuneJobMethodType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputOpenAIFinetuneJobMethodType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003637`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputOutputContent {
    Variant1(GatewayInferenceInputOutputText),
    Variant2(GatewayInferenceInputRefusal),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputOutputContent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputOutputContent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003630`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputOutputMessage {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputOutputMessageType,
    #[serde(rename = "role")]
    pub role: GatewayInferenceInputOutputMessageRole,
    #[serde(rename = "content")]
    pub content: Vec<GatewayInferenceInputOutputContent>,
    #[serde(rename = "status")]
    pub status: GatewayInferenceInputOutputMessageStatus,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputOutputMessage {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "type", "role", "content", "status"];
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
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("role", &self.role)?;
        map.serialize_entry("content", &self.content)?;
        map.serialize_entry("status", &self.status)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputOutputMessage {
    pub fn builder() -> GatewayInferenceInputOutputMessageBuilder {
        GatewayInferenceInputOutputMessageBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003630";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputOutputMessageBuilder {
    id: Option<String>,
    r#type: Option<GatewayInferenceInputOutputMessageType>,
    role: Option<GatewayInferenceInputOutputMessageRole>,
    content: Option<Vec<GatewayInferenceInputOutputContent>>,
    status: Option<GatewayInferenceInputOutputMessageStatus>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputOutputMessageBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn r#type(mut self, value: GatewayInferenceInputOutputMessageType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn role(mut self, value: GatewayInferenceInputOutputMessageRole) -> Self {
        self.role = Some(value);
        self
    }
    pub fn content(mut self, value: Vec<GatewayInferenceInputOutputContent>) -> Self {
        self.content = Some(value);
        self
    }
    pub fn status(mut self, value: GatewayInferenceInputOutputMessageStatus) -> Self {
        self.status = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputOutputMessage> {
        Ok(GatewayInferenceInputOutputMessage {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            role: self
                .role
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            content: self
                .content
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputOutputMessage> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputOutputMessage::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputOutputMessageBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputOutputMessageBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputOutputMessage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputOutputMessage([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003635`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputOutputMessageRole {
    Assistant,
}
impl GatewayInferenceInputOutputMessageRole {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Assistant => "assistant",
        }
    }
}
impl Serialize for GatewayInferenceInputOutputMessageRole {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputOutputMessageRole {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "assistant" => Ok(Self::Assistant),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputOutputMessageRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputOutputMessageRole([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003672`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputOutputMessageStatus {
    InProgress,
    Completed,
    Incomplete,
    Unknown(String),
}
impl GatewayInferenceInputOutputMessageStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::InProgress => "in_progress",
            Self::Completed => "completed",
            Self::Incomplete => "incomplete",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputOutputMessageStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputOutputMessageStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "in_progress" => Self::InProgress,
            "completed" => Self::Completed,
            "incomplete" => Self::Incomplete,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputOutputMessageStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputOutputMessageStatus([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003634`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputOutputMessageType {
    Message,
}
impl GatewayInferenceInputOutputMessageType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Message => "message",
        }
    }
}
impl Serialize for GatewayInferenceInputOutputMessageType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputOutputMessageType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "message" => Ok(Self::Message),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputOutputMessageType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputOutputMessageType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003639`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputOutputText {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputOutputTextType,
    #[serde(rename = "text")]
    pub text: String,
    #[serde(rename = "annotations")]
    pub annotations: Vec<GatewayInferenceInputAnnotation>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputOutputText {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "text", "annotations"];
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
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("text", &self.text)?;
        map.serialize_entry("annotations", &self.annotations)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputOutputText {
    pub fn builder() -> GatewayInferenceInputOutputTextBuilder {
        GatewayInferenceInputOutputTextBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003639";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputOutputTextBuilder {
    r#type: Option<GatewayInferenceInputOutputTextType>,
    text: Option<String>,
    annotations: Option<Vec<GatewayInferenceInputAnnotation>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputOutputTextBuilder {
    pub fn r#type(mut self, value: GatewayInferenceInputOutputTextType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn text(mut self, value: String) -> Self {
        self.text = Some(value);
        self
    }
    pub fn annotations(mut self, value: Vec<GatewayInferenceInputAnnotation>) -> Self {
        self.annotations = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputOutputText> {
        Ok(GatewayInferenceInputOutputText {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            text: self
                .text
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            annotations: self
                .annotations
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputOutputText> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputOutputText::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputOutputTextBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputOutputTextBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputOutputText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputOutputText([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003642`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputOutputTextType {
    OutputText,
}
impl GatewayInferenceInputOutputTextType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::OutputText => "output_text",
        }
    }
}
impl Serialize for GatewayInferenceInputOutputTextType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputOutputTextType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "output_text" => Ok(Self::OutputText),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputOutputTextType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputOutputTextType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005669`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputPortkeyBatchJob {
    #[serde(rename = "input_file_id")]
    pub input_file_id: String,
    #[serde(rename = "completion_window")]
    pub completion_window: GatewayInferenceInputPortkeyBatchJobCompletionWindow,
    #[serde(rename = "endpoint")]
    pub endpoint: GatewayInferenceInputPortkeyBatchJobEndpoint,
    #[serde(rename = "metadata", default)]
    pub metadata: Patch<GatewayInferenceInputPortkeyBatchJobMetadata>,
    #[serde(rename = "job_name", default)]
    pub job_name: Optional<String>,
    #[serde(rename = "output_data_config", default)]
    pub output_data_config: Optional<String>,
    #[serde(rename = "model")]
    pub model: String,
    #[serde(rename = "role_arn", default)]
    pub role_arn: Optional<String>,
    #[serde(rename = "portkey_options", default)]
    pub portkey_options: Optional<GatewayInferenceInputPortkeyBatchJobPortkeyOptions>,
    #[serde(rename = "provider_options", default)]
    pub provider_options: Optional<GatewayInferenceInputPortkeyBatchJobProviderOptions>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputPortkeyBatchJob {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "input_file_id",
            "completion_window",
            "endpoint",
            "metadata",
            "job_name",
            "output_data_config",
            "model",
            "role_arn",
            "portkey_options",
            "provider_options",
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
        map.serialize_entry("input_file_id", &self.input_file_id)?;
        map.serialize_entry("completion_window", &self.completion_window)?;
        map.serialize_entry("endpoint", &self.endpoint)?;
        if !self.metadata.is_unset() {
            map.serialize_entry("metadata", &self.metadata)?;
        }
        if !self.job_name.is_unset() {
            map.serialize_entry("job_name", &self.job_name)?;
        }
        if !self.output_data_config.is_unset() {
            map.serialize_entry("output_data_config", &self.output_data_config)?;
        }
        map.serialize_entry("model", &self.model)?;
        if !self.role_arn.is_unset() {
            map.serialize_entry("role_arn", &self.role_arn)?;
        }
        if !self.portkey_options.is_unset() {
            map.serialize_entry("portkey_options", &self.portkey_options)?;
        }
        if !self.provider_options.is_unset() {
            map.serialize_entry("provider_options", &self.provider_options)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputPortkeyBatchJob {
    pub fn builder() -> GatewayInferenceInputPortkeyBatchJobBuilder {
        GatewayInferenceInputPortkeyBatchJobBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005669";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputPortkeyBatchJobBuilder {
    input_file_id: Option<String>,
    completion_window: Option<GatewayInferenceInputPortkeyBatchJobCompletionWindow>,
    endpoint: Option<GatewayInferenceInputPortkeyBatchJobEndpoint>,
    metadata: Patch<GatewayInferenceInputPortkeyBatchJobMetadata>,
    job_name: Optional<String>,
    output_data_config: Optional<String>,
    model: Option<String>,
    role_arn: Optional<String>,
    portkey_options: Optional<GatewayInferenceInputPortkeyBatchJobPortkeyOptions>,
    provider_options: Optional<GatewayInferenceInputPortkeyBatchJobProviderOptions>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputPortkeyBatchJobBuilder {
    pub fn input_file_id(mut self, value: String) -> Self {
        self.input_file_id = Some(value);
        self
    }
    pub fn completion_window(
        mut self,
        value: GatewayInferenceInputPortkeyBatchJobCompletionWindow,
    ) -> Self {
        self.completion_window = Some(value);
        self
    }
    pub fn endpoint(mut self, value: GatewayInferenceInputPortkeyBatchJobEndpoint) -> Self {
        self.endpoint = Some(value);
        self
    }
    pub fn metadata(mut self, value: Patch<GatewayInferenceInputPortkeyBatchJobMetadata>) -> Self {
        self.metadata = value;
        self
    }
    pub fn job_name(mut self, value: Optional<String>) -> Self {
        self.job_name = value;
        self
    }
    pub fn output_data_config(mut self, value: Optional<String>) -> Self {
        self.output_data_config = value;
        self
    }
    pub fn model(mut self, value: String) -> Self {
        self.model = Some(value);
        self
    }
    pub fn role_arn(mut self, value: Optional<String>) -> Self {
        self.role_arn = value;
        self
    }
    pub fn portkey_options(
        mut self,
        value: Optional<GatewayInferenceInputPortkeyBatchJobPortkeyOptions>,
    ) -> Self {
        self.portkey_options = value;
        self
    }
    pub fn provider_options(
        mut self,
        value: Optional<GatewayInferenceInputPortkeyBatchJobProviderOptions>,
    ) -> Self {
        self.provider_options = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputPortkeyBatchJob> {
        Ok(GatewayInferenceInputPortkeyBatchJob {
            input_file_id: self
                .input_file_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            completion_window: self
                .completion_window
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            endpoint: self
                .endpoint
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            metadata: self.metadata,
            job_name: self.job_name,
            output_data_config: self.output_data_config,
            model: self
                .model
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            role_arn: self.role_arn,
            portkey_options: self.portkey_options,
            provider_options: self.provider_options,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputPortkeyBatchJob> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputPortkeyBatchJob::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputPortkeyBatchJobBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputPortkeyBatchJobBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputPortkeyBatchJob {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputPortkeyBatchJob([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005673`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputPortkeyBatchJobCompletionWindow {
    Immediate,
    Model24h,
    Unknown(String),
}
impl GatewayInferenceInputPortkeyBatchJobCompletionWindow {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Immediate => "immediate",
            Self::Model24h => "24h",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputPortkeyBatchJobCompletionWindow {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputPortkeyBatchJobCompletionWindow {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "immediate" => Self::Immediate,
            "24h" => Self::Model24h,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputPortkeyBatchJobCompletionWindow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputPortkeyBatchJobCompletionWindow([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005676`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputPortkeyBatchJobEndpoint {
    V1ChatCompletions,
    V1Completions,
    V1Embeddings,
    Unknown(String),
}
impl GatewayInferenceInputPortkeyBatchJobEndpoint {
    pub fn as_str(&self) -> &str {
        match self {
            Self::V1ChatCompletions => "/v1/chat/completions",
            Self::V1Completions => "/v1/completions",
            Self::V1Embeddings => "/v1/embeddings",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputPortkeyBatchJobEndpoint {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputPortkeyBatchJobEndpoint {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "/v1/chat/completions" => Self::V1ChatCompletions,
            "/v1/completions" => Self::V1Completions,
            "/v1/embeddings" => Self::V1Embeddings,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputPortkeyBatchJobEndpoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputPortkeyBatchJobEndpoint([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005682`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceInputPortkeyBatchJobMetadata(
    Intersection<GatewayInferenceInputPortkeyBatchJobMetadataLeft, GatewayJsonObject>,
);
impl GatewayInferenceInputPortkeyBatchJobMetadata {
    pub fn new(
        left: GatewayInferenceInputPortkeyBatchJobMetadataLeft,
        right: GatewayJsonObject,
    ) -> crate::Result<Self> {
        Intersection::new(left, right).map(Self)
    }
    pub fn left(&self) -> &GatewayInferenceInputPortkeyBatchJobMetadataLeft {
        self.0.left()
    }
    pub fn right(&self) -> &GatewayJsonObject {
        self.0.right()
    }
}
impl fmt::Debug for GatewayInferenceInputPortkeyBatchJobMetadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputPortkeyBatchJobMetadata([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005683`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputPortkeyBatchJobMetadataLeft {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputPortkeyBatchJobMetadataLeft {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputPortkeyBatchJobMetadataLeft {
    pub fn builder() -> GatewayInferenceInputPortkeyBatchJobMetadataLeftBuilder {
        GatewayInferenceInputPortkeyBatchJobMetadataLeftBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005683";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputPortkeyBatchJobMetadataLeftBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputPortkeyBatchJobMetadataLeftBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputPortkeyBatchJobMetadataLeft> {
        Ok(GatewayInferenceInputPortkeyBatchJobMetadataLeft {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputPortkeyBatchJobMetadataLeft> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputPortkeyBatchJobMetadataLeft::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputPortkeyBatchJobMetadataLeftBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputPortkeyBatchJobMetadataLeftBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputPortkeyBatchJobMetadataLeft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputPortkeyBatchJobMetadataLeft([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005692`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputPortkeyBatchJobPortkeyOptions {
    #[serde(rename = "x-portkey-virtual-key")]
    pub x_portkey_virtual_key: String,
    #[serde(rename = "x-portkey-aws-s3-bucket", default)]
    pub x_portkey_aws_s3_bucket: Optional<String>,
    #[serde(rename = "x-portkey-vertex-storage-bucket-name", default)]
    pub x_portkey_vertex_storage_bucket_name: Optional<String>,
    #[serde(rename = "x-portkey-provider-model", default)]
    pub x_portkey_provider_model: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputPortkeyBatchJobPortkeyOptions {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "x-portkey-virtual-key",
            "x-portkey-aws-s3-bucket",
            "x-portkey-vertex-storage-bucket-name",
            "x-portkey-provider-model",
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
        map.serialize_entry("x-portkey-virtual-key", &self.x_portkey_virtual_key)?;
        if !self.x_portkey_aws_s3_bucket.is_unset() {
            map.serialize_entry("x-portkey-aws-s3-bucket", &self.x_portkey_aws_s3_bucket)?;
        }
        if !self.x_portkey_vertex_storage_bucket_name.is_unset() {
            map.serialize_entry(
                "x-portkey-vertex-storage-bucket-name",
                &self.x_portkey_vertex_storage_bucket_name,
            )?;
        }
        if !self.x_portkey_provider_model.is_unset() {
            map.serialize_entry("x-portkey-provider-model", &self.x_portkey_provider_model)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputPortkeyBatchJobPortkeyOptions {
    pub fn builder() -> GatewayInferenceInputPortkeyBatchJobPortkeyOptionsBuilder {
        GatewayInferenceInputPortkeyBatchJobPortkeyOptionsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005692";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputPortkeyBatchJobPortkeyOptionsBuilder {
    x_portkey_virtual_key: Option<String>,
    x_portkey_aws_s3_bucket: Optional<String>,
    x_portkey_vertex_storage_bucket_name: Optional<String>,
    x_portkey_provider_model: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputPortkeyBatchJobPortkeyOptionsBuilder {
    pub fn x_portkey_virtual_key(mut self, value: String) -> Self {
        self.x_portkey_virtual_key = Some(value);
        self
    }
    pub fn x_portkey_aws_s3_bucket(mut self, value: Optional<String>) -> Self {
        self.x_portkey_aws_s3_bucket = value;
        self
    }
    pub fn x_portkey_vertex_storage_bucket_name(mut self, value: Optional<String>) -> Self {
        self.x_portkey_vertex_storage_bucket_name = value;
        self
    }
    pub fn x_portkey_provider_model(mut self, value: Optional<String>) -> Self {
        self.x_portkey_provider_model = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputPortkeyBatchJobPortkeyOptions> {
        Ok(GatewayInferenceInputPortkeyBatchJobPortkeyOptions {
            x_portkey_virtual_key: self
                .x_portkey_virtual_key
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            x_portkey_aws_s3_bucket: self.x_portkey_aws_s3_bucket,
            x_portkey_vertex_storage_bucket_name: self.x_portkey_vertex_storage_bucket_name,
            x_portkey_provider_model: self.x_portkey_provider_model,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputPortkeyBatchJobPortkeyOptions> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputPortkeyBatchJobPortkeyOptions::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputPortkeyBatchJobPortkeyOptionsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputPortkeyBatchJobPortkeyOptionsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputPortkeyBatchJobPortkeyOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputPortkeyBatchJobPortkeyOptions([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005702`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputPortkeyBatchJobProviderOptions {
    Variant1(GatewayInferenceInputPortkeyBatchJobProviderOptionsVariant1),
    Variant2(GatewayInferenceInputPortkeyBatchJobProviderOptionsVariant2),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputPortkeyBatchJobProviderOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputPortkeyBatchJobProviderOptions([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005703`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputPortkeyBatchJobProviderOptionsVariant1 {
    #[serde(rename = "job_name", default)]
    pub job_name: Optional<String>,
    #[serde(rename = "output_data_config", default)]
    pub output_data_config: Optional<String>,
    #[serde(rename = "model")]
    pub model: String,
    #[serde(rename = "role_arn")]
    pub role_arn: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputPortkeyBatchJobProviderOptionsVariant1 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["job_name", "output_data_config", "model", "role_arn"];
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
        if !self.job_name.is_unset() {
            map.serialize_entry("job_name", &self.job_name)?;
        }
        if !self.output_data_config.is_unset() {
            map.serialize_entry("output_data_config", &self.output_data_config)?;
        }
        map.serialize_entry("model", &self.model)?;
        map.serialize_entry("role_arn", &self.role_arn)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputPortkeyBatchJobProviderOptionsVariant1 {
    pub fn builder() -> GatewayInferenceInputPortkeyBatchJobProviderOptionsVariant1Builder {
        GatewayInferenceInputPortkeyBatchJobProviderOptionsVariant1Builder::default()
    }
    pub const SCHEMA: &'static str = "s005703";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputPortkeyBatchJobProviderOptionsVariant1Builder {
    job_name: Optional<String>,
    output_data_config: Optional<String>,
    model: Option<String>,
    role_arn: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputPortkeyBatchJobProviderOptionsVariant1Builder {
    pub fn job_name(mut self, value: Optional<String>) -> Self {
        self.job_name = value;
        self
    }
    pub fn output_data_config(mut self, value: Optional<String>) -> Self {
        self.output_data_config = value;
        self
    }
    pub fn model(mut self, value: String) -> Self {
        self.model = Some(value);
        self
    }
    pub fn role_arn(mut self, value: String) -> Self {
        self.role_arn = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceInputPortkeyBatchJobProviderOptionsVariant1> {
        Ok(
            GatewayInferenceInputPortkeyBatchJobProviderOptionsVariant1 {
                job_name: self.job_name,
                output_data_config: self.output_data_config,
                model: self
                    .model
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                role_arn: self
                    .role_arn
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputPortkeyBatchJobProviderOptionsVariant1> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputPortkeyBatchJobProviderOptionsVariant1::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputPortkeyBatchJobProviderOptionsVariant1Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceInputPortkeyBatchJobProviderOptionsVariant1Builder([REDACTED])",
        )
    }
}
impl fmt::Debug for GatewayInferenceInputPortkeyBatchJobProviderOptionsVariant1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputPortkeyBatchJobProviderOptionsVariant1([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005711`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputPortkeyBatchJobProviderOptionsVariant2 {
    #[serde(rename = "job_name", default)]
    pub job_name: Optional<String>,
    #[serde(rename = "output_data_config", default)]
    pub output_data_config: Optional<String>,
    #[serde(rename = "model")]
    pub model: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputPortkeyBatchJobProviderOptionsVariant2 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["job_name", "output_data_config", "model"];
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
        if !self.job_name.is_unset() {
            map.serialize_entry("job_name", &self.job_name)?;
        }
        if !self.output_data_config.is_unset() {
            map.serialize_entry("output_data_config", &self.output_data_config)?;
        }
        map.serialize_entry("model", &self.model)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputPortkeyBatchJobProviderOptionsVariant2 {
    pub fn builder() -> GatewayInferenceInputPortkeyBatchJobProviderOptionsVariant2Builder {
        GatewayInferenceInputPortkeyBatchJobProviderOptionsVariant2Builder::default()
    }
    pub const SCHEMA: &'static str = "s005711";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputPortkeyBatchJobProviderOptionsVariant2Builder {
    job_name: Optional<String>,
    output_data_config: Optional<String>,
    model: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputPortkeyBatchJobProviderOptionsVariant2Builder {
    pub fn job_name(mut self, value: Optional<String>) -> Self {
        self.job_name = value;
        self
    }
    pub fn output_data_config(mut self, value: Optional<String>) -> Self {
        self.output_data_config = value;
        self
    }
    pub fn model(mut self, value: String) -> Self {
        self.model = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceInputPortkeyBatchJobProviderOptionsVariant2> {
        Ok(
            GatewayInferenceInputPortkeyBatchJobProviderOptionsVariant2 {
                job_name: self.job_name,
                output_data_config: self.output_data_config,
                model: self
                    .model
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputPortkeyBatchJobProviderOptionsVariant2> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputPortkeyBatchJobProviderOptionsVariant2::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputPortkeyBatchJobProviderOptionsVariant2Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceInputPortkeyBatchJobProviderOptionsVariant2Builder([REDACTED])",
        )
    }
}
impl fmt::Debug for GatewayInferenceInputPortkeyBatchJobProviderOptionsVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputPortkeyBatchJobProviderOptionsVariant2([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004976`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputPortkeyFinetuneJob {
    #[serde(rename = "model")]
    pub model: String,
    #[serde(rename = "training_file")]
    pub training_file: String,
    #[serde(rename = "validation_file", default)]
    pub validation_file: Optional<String>,
    #[serde(rename = "suffix")]
    pub suffix: String,
    #[serde(rename = "method")]
    pub method: GatewayInferenceInputPortkeyFinetuneJobMethod,
    #[serde(rename = "job_name", default)]
    pub job_name: Optional<String>,
    #[serde(rename = "role_arn", default)]
    pub role_arn: Optional<String>,
    #[serde(rename = "output_file", default)]
    pub output_file: Optional<String>,
    #[serde(rename = "portkey_options", default)]
    pub portkey_options: Optional<GatewayInferenceInputPortkeyFinetuneJobPortkeyOptions>,
    #[serde(rename = "provider_options", default)]
    pub provider_options: Optional<GatewayInferenceInputPortkeyFinetuneJobProviderOptions>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputPortkeyFinetuneJob {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "model",
            "training_file",
            "validation_file",
            "suffix",
            "method",
            "job_name",
            "role_arn",
            "output_file",
            "portkey_options",
            "provider_options",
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
        map.serialize_entry("model", &self.model)?;
        map.serialize_entry("training_file", &self.training_file)?;
        if !self.validation_file.is_unset() {
            map.serialize_entry("validation_file", &self.validation_file)?;
        }
        map.serialize_entry("suffix", &self.suffix)?;
        map.serialize_entry("method", &self.method)?;
        if !self.job_name.is_unset() {
            map.serialize_entry("job_name", &self.job_name)?;
        }
        if !self.role_arn.is_unset() {
            map.serialize_entry("role_arn", &self.role_arn)?;
        }
        if !self.output_file.is_unset() {
            map.serialize_entry("output_file", &self.output_file)?;
        }
        if !self.portkey_options.is_unset() {
            map.serialize_entry("portkey_options", &self.portkey_options)?;
        }
        if !self.provider_options.is_unset() {
            map.serialize_entry("provider_options", &self.provider_options)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputPortkeyFinetuneJob {
    pub fn builder() -> GatewayInferenceInputPortkeyFinetuneJobBuilder {
        GatewayInferenceInputPortkeyFinetuneJobBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004976";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputPortkeyFinetuneJobBuilder {
    model: Option<String>,
    training_file: Option<String>,
    validation_file: Optional<String>,
    suffix: Option<String>,
    method: Option<GatewayInferenceInputPortkeyFinetuneJobMethod>,
    job_name: Optional<String>,
    role_arn: Optional<String>,
    output_file: Optional<String>,
    portkey_options: Optional<GatewayInferenceInputPortkeyFinetuneJobPortkeyOptions>,
    provider_options: Optional<GatewayInferenceInputPortkeyFinetuneJobProviderOptions>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputPortkeyFinetuneJobBuilder {
    pub fn model(mut self, value: String) -> Self {
        self.model = Some(value);
        self
    }
    pub fn training_file(mut self, value: String) -> Self {
        self.training_file = Some(value);
        self
    }
    pub fn validation_file(mut self, value: Optional<String>) -> Self {
        self.validation_file = value;
        self
    }
    pub fn suffix(mut self, value: String) -> Self {
        self.suffix = Some(value);
        self
    }
    pub fn method(mut self, value: GatewayInferenceInputPortkeyFinetuneJobMethod) -> Self {
        self.method = Some(value);
        self
    }
    pub fn job_name(mut self, value: Optional<String>) -> Self {
        self.job_name = value;
        self
    }
    pub fn role_arn(mut self, value: Optional<String>) -> Self {
        self.role_arn = value;
        self
    }
    pub fn output_file(mut self, value: Optional<String>) -> Self {
        self.output_file = value;
        self
    }
    pub fn portkey_options(
        mut self,
        value: Optional<GatewayInferenceInputPortkeyFinetuneJobPortkeyOptions>,
    ) -> Self {
        self.portkey_options = value;
        self
    }
    pub fn provider_options(
        mut self,
        value: Optional<GatewayInferenceInputPortkeyFinetuneJobProviderOptions>,
    ) -> Self {
        self.provider_options = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputPortkeyFinetuneJob> {
        Ok(GatewayInferenceInputPortkeyFinetuneJob {
            model: self
                .model
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            training_file: self
                .training_file
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            validation_file: self.validation_file,
            suffix: self
                .suffix
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            method: self
                .method
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            job_name: self.job_name,
            role_arn: self.role_arn,
            output_file: self.output_file,
            portkey_options: self.portkey_options,
            provider_options: self.provider_options,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputPortkeyFinetuneJob> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputPortkeyFinetuneJob::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputPortkeyFinetuneJobBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputPortkeyFinetuneJobBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputPortkeyFinetuneJob {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputPortkeyFinetuneJob([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004984`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputPortkeyFinetuneJobMethod {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputPortkeyFinetuneJobMethodType,
    #[serde(rename = "supervised", default)]
    pub supervised: Optional<GatewayInferenceInputPortkeyFinetuneJobMethodSupervised>,
    #[serde(rename = "dpo", default)]
    pub dpo: Optional<GatewayInferenceInputPortkeyFinetuneJobMethodDpo>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputPortkeyFinetuneJobMethod {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "supervised", "dpo"];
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
        map.serialize_entry("type", &self.r#type)?;
        if !self.supervised.is_unset() {
            map.serialize_entry("supervised", &self.supervised)?;
        }
        if !self.dpo.is_unset() {
            map.serialize_entry("dpo", &self.dpo)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputPortkeyFinetuneJobMethod {
    pub fn builder() -> GatewayInferenceInputPortkeyFinetuneJobMethodBuilder {
        GatewayInferenceInputPortkeyFinetuneJobMethodBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004984";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputPortkeyFinetuneJobMethodBuilder {
    r#type: Option<GatewayInferenceInputPortkeyFinetuneJobMethodType>,
    supervised: Optional<GatewayInferenceInputPortkeyFinetuneJobMethodSupervised>,
    dpo: Optional<GatewayInferenceInputPortkeyFinetuneJobMethodDpo>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputPortkeyFinetuneJobMethodBuilder {
    pub fn r#type(mut self, value: GatewayInferenceInputPortkeyFinetuneJobMethodType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn supervised(
        mut self,
        value: Optional<GatewayInferenceInputPortkeyFinetuneJobMethodSupervised>,
    ) -> Self {
        self.supervised = value;
        self
    }
    pub fn dpo(
        mut self,
        value: Optional<GatewayInferenceInputPortkeyFinetuneJobMethodDpo>,
    ) -> Self {
        self.dpo = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputPortkeyFinetuneJobMethod> {
        Ok(GatewayInferenceInputPortkeyFinetuneJobMethod {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            supervised: self.supervised,
            dpo: self.dpo,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputPortkeyFinetuneJobMethod> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputPortkeyFinetuneJobMethod::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputPortkeyFinetuneJobMethodBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputPortkeyFinetuneJobMethodBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputPortkeyFinetuneJobMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputPortkeyFinetuneJobMethod([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004998`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputPortkeyFinetuneJobMethodDpo {
    #[serde(rename = "hyperparameters")]
    pub hyperparameters: GatewayInferenceInputPortkeyFinetuneJobMethodDpoHyperparameters,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputPortkeyFinetuneJobMethodDpo {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["hyperparameters"];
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
        map.serialize_entry("hyperparameters", &self.hyperparameters)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputPortkeyFinetuneJobMethodDpo {
    pub fn builder() -> GatewayInferenceInputPortkeyFinetuneJobMethodDpoBuilder {
        GatewayInferenceInputPortkeyFinetuneJobMethodDpoBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004998";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputPortkeyFinetuneJobMethodDpoBuilder {
    hyperparameters: Option<GatewayInferenceInputPortkeyFinetuneJobMethodDpoHyperparameters>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputPortkeyFinetuneJobMethodDpoBuilder {
    pub fn hyperparameters(
        mut self,
        value: GatewayInferenceInputPortkeyFinetuneJobMethodDpoHyperparameters,
    ) -> Self {
        self.hyperparameters = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputPortkeyFinetuneJobMethodDpo> {
        Ok(GatewayInferenceInputPortkeyFinetuneJobMethodDpo {
            hyperparameters: self
                .hyperparameters
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputPortkeyFinetuneJobMethodDpo> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputPortkeyFinetuneJobMethodDpo::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputPortkeyFinetuneJobMethodDpoBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputPortkeyFinetuneJobMethodDpoBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputPortkeyFinetuneJobMethodDpo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputPortkeyFinetuneJobMethodDpo([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005000`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputPortkeyFinetuneJobMethodDpoHyperparameters {
    #[serde(rename = "n_epochs")]
    pub n_epochs: FiniteNumber,
    #[serde(rename = "learning_rate_multiplier")]
    pub learning_rate_multiplier: FiniteNumber,
    #[serde(rename = "batch_size")]
    pub batch_size: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputPortkeyFinetuneJobMethodDpoHyperparameters {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["n_epochs", "learning_rate_multiplier", "batch_size"];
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
        map.serialize_entry("n_epochs", &self.n_epochs)?;
        map.serialize_entry("learning_rate_multiplier", &self.learning_rate_multiplier)?;
        map.serialize_entry("batch_size", &self.batch_size)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputPortkeyFinetuneJobMethodDpoHyperparameters {
    pub fn builder() -> GatewayInferenceInputPortkeyFinetuneJobMethodDpoHyperparametersBuilder {
        GatewayInferenceInputPortkeyFinetuneJobMethodDpoHyperparametersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005000";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputPortkeyFinetuneJobMethodDpoHyperparametersBuilder {
    n_epochs: Option<FiniteNumber>,
    learning_rate_multiplier: Option<FiniteNumber>,
    batch_size: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputPortkeyFinetuneJobMethodDpoHyperparametersBuilder {
    pub fn n_epochs(mut self, value: FiniteNumber) -> Self {
        self.n_epochs = Some(value);
        self
    }
    pub fn learning_rate_multiplier(mut self, value: FiniteNumber) -> Self {
        self.learning_rate_multiplier = Some(value);
        self
    }
    pub fn batch_size(mut self, value: FiniteNumber) -> Self {
        self.batch_size = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceInputPortkeyFinetuneJobMethodDpoHyperparameters> {
        Ok(
            GatewayInferenceInputPortkeyFinetuneJobMethodDpoHyperparameters {
                n_epochs: self
                    .n_epochs
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                learning_rate_multiplier: self
                    .learning_rate_multiplier
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                batch_size: self
                    .batch_size
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputPortkeyFinetuneJobMethodDpoHyperparameters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputPortkeyFinetuneJobMethodDpoHyperparameters::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputPortkeyFinetuneJobMethodDpoHyperparametersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceInputPortkeyFinetuneJobMethodDpoHyperparametersBuilder([REDACTED])",
        )
    }
}
impl fmt::Debug for GatewayInferenceInputPortkeyFinetuneJobMethodDpoHyperparameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputPortkeyFinetuneJobMethodDpoHyperparameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004990`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputPortkeyFinetuneJobMethodSupervised {
    #[serde(rename = "hyperparameters")]
    pub hyperparameters: GatewayInferenceInputPortkeyFinetuneJobMethodSupervisedHyperparameters,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputPortkeyFinetuneJobMethodSupervised {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["hyperparameters"];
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
        map.serialize_entry("hyperparameters", &self.hyperparameters)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputPortkeyFinetuneJobMethodSupervised {
    pub fn builder() -> GatewayInferenceInputPortkeyFinetuneJobMethodSupervisedBuilder {
        GatewayInferenceInputPortkeyFinetuneJobMethodSupervisedBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004990";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputPortkeyFinetuneJobMethodSupervisedBuilder {
    hyperparameters: Option<GatewayInferenceInputPortkeyFinetuneJobMethodSupervisedHyperparameters>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputPortkeyFinetuneJobMethodSupervisedBuilder {
    pub fn hyperparameters(
        mut self,
        value: GatewayInferenceInputPortkeyFinetuneJobMethodSupervisedHyperparameters,
    ) -> Self {
        self.hyperparameters = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputPortkeyFinetuneJobMethodSupervised> {
        Ok(GatewayInferenceInputPortkeyFinetuneJobMethodSupervised {
            hyperparameters: self
                .hyperparameters
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputPortkeyFinetuneJobMethodSupervised> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputPortkeyFinetuneJobMethodSupervised::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputPortkeyFinetuneJobMethodSupervisedBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputPortkeyFinetuneJobMethodSupervisedBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputPortkeyFinetuneJobMethodSupervised {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputPortkeyFinetuneJobMethodSupervised([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004992`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputPortkeyFinetuneJobMethodSupervisedHyperparameters {
    #[serde(rename = "n_epochs")]
    pub n_epochs: FiniteNumber,
    #[serde(rename = "learning_rate_multiplier")]
    pub learning_rate_multiplier: FiniteNumber,
    #[serde(rename = "batch_size")]
    pub batch_size: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputPortkeyFinetuneJobMethodSupervisedHyperparameters {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["n_epochs", "learning_rate_multiplier", "batch_size"];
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
        map.serialize_entry("n_epochs", &self.n_epochs)?;
        map.serialize_entry("learning_rate_multiplier", &self.learning_rate_multiplier)?;
        map.serialize_entry("batch_size", &self.batch_size)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputPortkeyFinetuneJobMethodSupervisedHyperparameters {
    pub fn builder() -> GatewayInferenceInputPortkeyFinetuneJobMethodSupervisedHyperparametersBuilder
    {
        GatewayInferenceInputPortkeyFinetuneJobMethodSupervisedHyperparametersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004992";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputPortkeyFinetuneJobMethodSupervisedHyperparametersBuilder {
    n_epochs: Option<FiniteNumber>,
    learning_rate_multiplier: Option<FiniteNumber>,
    batch_size: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputPortkeyFinetuneJobMethodSupervisedHyperparametersBuilder {
    pub fn n_epochs(mut self, value: FiniteNumber) -> Self {
        self.n_epochs = Some(value);
        self
    }
    pub fn learning_rate_multiplier(mut self, value: FiniteNumber) -> Self {
        self.learning_rate_multiplier = Some(value);
        self
    }
    pub fn batch_size(mut self, value: FiniteNumber) -> Self {
        self.batch_size = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceInputPortkeyFinetuneJobMethodSupervisedHyperparameters> {
        Ok(
            GatewayInferenceInputPortkeyFinetuneJobMethodSupervisedHyperparameters {
                n_epochs: self
                    .n_epochs
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                learning_rate_multiplier: self
                    .learning_rate_multiplier
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                batch_size: self
                    .batch_size
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputPortkeyFinetuneJobMethodSupervisedHyperparameters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputPortkeyFinetuneJobMethodSupervisedHyperparameters::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputPortkeyFinetuneJobMethodSupervisedHyperparametersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputPortkeyFinetuneJobMethodSupervisedHyperparametersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputPortkeyFinetuneJobMethodSupervisedHyperparameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceInputPortkeyFinetuneJobMethodSupervisedHyperparameters([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s004986`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputPortkeyFinetuneJobMethodType {
    Supervised,
    Dpo,
    Unknown(String),
}
impl GatewayInferenceInputPortkeyFinetuneJobMethodType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Supervised => "supervised",
            Self::Dpo => "dpo",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputPortkeyFinetuneJobMethodType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputPortkeyFinetuneJobMethodType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "supervised" => Self::Supervised,
            "dpo" => Self::Dpo,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputPortkeyFinetuneJobMethodType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputPortkeyFinetuneJobMethodType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005012`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputPortkeyFinetuneJobPortkeyOptions {
    #[serde(rename = "x-portkey-virtual-key")]
    pub x_portkey_virtual_key: String,
    #[serde(rename = "x-portkey-aws-s3-bucket", default)]
    pub x_portkey_aws_s3_bucket: Optional<String>,
    #[serde(rename = "x-portkey-vertex-storage-bucket-name", default)]
    pub x_portkey_vertex_storage_bucket_name: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputPortkeyFinetuneJobPortkeyOptions {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "x-portkey-virtual-key",
            "x-portkey-aws-s3-bucket",
            "x-portkey-vertex-storage-bucket-name",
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
        map.serialize_entry("x-portkey-virtual-key", &self.x_portkey_virtual_key)?;
        if !self.x_portkey_aws_s3_bucket.is_unset() {
            map.serialize_entry("x-portkey-aws-s3-bucket", &self.x_portkey_aws_s3_bucket)?;
        }
        if !self.x_portkey_vertex_storage_bucket_name.is_unset() {
            map.serialize_entry(
                "x-portkey-vertex-storage-bucket-name",
                &self.x_portkey_vertex_storage_bucket_name,
            )?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputPortkeyFinetuneJobPortkeyOptions {
    pub fn builder() -> GatewayInferenceInputPortkeyFinetuneJobPortkeyOptionsBuilder {
        GatewayInferenceInputPortkeyFinetuneJobPortkeyOptionsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005012";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputPortkeyFinetuneJobPortkeyOptionsBuilder {
    x_portkey_virtual_key: Option<String>,
    x_portkey_aws_s3_bucket: Optional<String>,
    x_portkey_vertex_storage_bucket_name: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputPortkeyFinetuneJobPortkeyOptionsBuilder {
    pub fn x_portkey_virtual_key(mut self, value: String) -> Self {
        self.x_portkey_virtual_key = Some(value);
        self
    }
    pub fn x_portkey_aws_s3_bucket(mut self, value: Optional<String>) -> Self {
        self.x_portkey_aws_s3_bucket = value;
        self
    }
    pub fn x_portkey_vertex_storage_bucket_name(mut self, value: Optional<String>) -> Self {
        self.x_portkey_vertex_storage_bucket_name = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputPortkeyFinetuneJobPortkeyOptions> {
        Ok(GatewayInferenceInputPortkeyFinetuneJobPortkeyOptions {
            x_portkey_virtual_key: self
                .x_portkey_virtual_key
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            x_portkey_aws_s3_bucket: self.x_portkey_aws_s3_bucket,
            x_portkey_vertex_storage_bucket_name: self.x_portkey_vertex_storage_bucket_name,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputPortkeyFinetuneJobPortkeyOptions> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputPortkeyFinetuneJobPortkeyOptions::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputPortkeyFinetuneJobPortkeyOptionsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputPortkeyFinetuneJobPortkeyOptionsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputPortkeyFinetuneJobPortkeyOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputPortkeyFinetuneJobPortkeyOptions([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005020`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputPortkeyFinetuneJobProviderOptions {
    #[serde(rename = "job_name", default)]
    pub job_name: Optional<String>,
    #[serde(rename = "role_arn", default)]
    pub role_arn: Optional<String>,
    #[serde(rename = "output_file", default)]
    pub output_file: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputPortkeyFinetuneJobProviderOptions {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["job_name", "role_arn", "output_file"];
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
        if !self.job_name.is_unset() {
            map.serialize_entry("job_name", &self.job_name)?;
        }
        if !self.role_arn.is_unset() {
            map.serialize_entry("role_arn", &self.role_arn)?;
        }
        if !self.output_file.is_unset() {
            map.serialize_entry("output_file", &self.output_file)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputPortkeyFinetuneJobProviderOptions {
    pub fn builder() -> GatewayInferenceInputPortkeyFinetuneJobProviderOptionsBuilder {
        GatewayInferenceInputPortkeyFinetuneJobProviderOptionsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005020";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputPortkeyFinetuneJobProviderOptionsBuilder {
    job_name: Optional<String>,
    role_arn: Optional<String>,
    output_file: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputPortkeyFinetuneJobProviderOptionsBuilder {
    pub fn job_name(mut self, value: Optional<String>) -> Self {
        self.job_name = value;
        self
    }
    pub fn role_arn(mut self, value: Optional<String>) -> Self {
        self.role_arn = value;
        self
    }
    pub fn output_file(mut self, value: Optional<String>) -> Self {
        self.output_file = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputPortkeyFinetuneJobProviderOptions> {
        Ok(GatewayInferenceInputPortkeyFinetuneJobProviderOptions {
            job_name: self.job_name,
            role_arn: self.role_arn,
            output_file: self.output_file,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputPortkeyFinetuneJobProviderOptions> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputPortkeyFinetuneJobProviderOptions::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputPortkeyFinetuneJobProviderOptionsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputPortkeyFinetuneJobProviderOptionsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputPortkeyFinetuneJobProviderOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputPortkeyFinetuneJobProviderOptions([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003406`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputReasoning {
    #[serde(rename = "effort", default)]
    pub effort: Patch<GatewayInferenceInputReasoningEffort>,
    #[serde(rename = "generate_summary", default)]
    pub generate_summary: Patch<GatewayInferenceInputReasoningGenerateSummary>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputReasoning {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["effort", "generate_summary"];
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
        if !self.effort.is_unset() {
            map.serialize_entry("effort", &self.effort)?;
        }
        if !self.generate_summary.is_unset() {
            map.serialize_entry("generate_summary", &self.generate_summary)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputReasoning {
    pub fn builder() -> GatewayInferenceInputReasoningBuilder {
        GatewayInferenceInputReasoningBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003406";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputReasoningBuilder {
    effort: Patch<GatewayInferenceInputReasoningEffort>,
    generate_summary: Patch<GatewayInferenceInputReasoningGenerateSummary>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputReasoningBuilder {
    pub fn effort(mut self, value: Patch<GatewayInferenceInputReasoningEffort>) -> Self {
        self.effort = value;
        self
    }
    pub fn generate_summary(
        mut self,
        value: Patch<GatewayInferenceInputReasoningGenerateSummary>,
    ) -> Self {
        self.generate_summary = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputReasoning> {
        Ok(GatewayInferenceInputReasoning {
            effort: self.effort,
            generate_summary: self.generate_summary,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputReasoning> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputReasoning::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputReasoningBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputReasoningBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputReasoning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputReasoning([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003410`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceInputReasoningEffort(
    Nullable<GatewayInferenceInputReasoningEffortValueValue>,
);
impl GatewayInferenceInputReasoningEffort {
    pub fn new(value: Nullable<GatewayInferenceInputReasoningEffortValueValue>) -> Self {
        Self(value)
    }
    pub fn as_inner(&self) -> &Nullable<GatewayInferenceInputReasoningEffortValueValue> {
        &self.0
    }
    pub fn into_inner(self) -> Nullable<GatewayInferenceInputReasoningEffortValueValue> {
        self.0
    }
}
impl fmt::Debug for GatewayInferenceInputReasoningEffort {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputReasoningEffort([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003412`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputReasoningEffortValueValue {
    Low,
    Medium,
    High,
    Unknown(String),
}
impl GatewayInferenceInputReasoningEffortValueValue {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputReasoningEffortValueValue {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputReasoningEffortValueValue {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "low" => Self::Low,
            "medium" => Self::Medium,
            "high" => Self::High,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputReasoningEffortValueValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputReasoningEffortValueValue([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003418`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputReasoningGenerateSummary {
    Concise,
    Detailed,
    Unknown(String),
}
impl GatewayInferenceInputReasoningGenerateSummary {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Concise => "concise",
            Self::Detailed => "detailed",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputReasoningGenerateSummary {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputReasoningGenerateSummary {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "concise" => Self::Concise,
            "detailed" => Self::Detailed,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputReasoningGenerateSummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputReasoningGenerateSummary([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003850`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputReasoningItem {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputReasoningItemType,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "summary")]
    pub summary: Vec<GatewayInferenceInputReasoningItemSummaryItem>,
    #[serde(rename = "status", default)]
    pub status: Optional<GatewayInferenceInputReasoningItemStatus>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputReasoningItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "id", "summary", "status"];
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
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("summary", &self.summary)?;
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputReasoningItem {
    pub fn builder() -> GatewayInferenceInputReasoningItemBuilder {
        GatewayInferenceInputReasoningItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003850";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputReasoningItemBuilder {
    r#type: Option<GatewayInferenceInputReasoningItemType>,
    id: Option<String>,
    summary: Option<Vec<GatewayInferenceInputReasoningItemSummaryItem>>,
    status: Optional<GatewayInferenceInputReasoningItemStatus>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputReasoningItemBuilder {
    pub fn r#type(mut self, value: GatewayInferenceInputReasoningItemType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn summary(mut self, value: Vec<GatewayInferenceInputReasoningItemSummaryItem>) -> Self {
        self.summary = Some(value);
        self
    }
    pub fn status(mut self, value: Optional<GatewayInferenceInputReasoningItemStatus>) -> Self {
        self.status = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputReasoningItem> {
        Ok(GatewayInferenceInputReasoningItem {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            summary: self
                .summary
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self.status,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputReasoningItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputReasoningItem::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputReasoningItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputReasoningItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputReasoningItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputReasoningItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003861`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputReasoningItemStatus {
    InProgress,
    Completed,
    Incomplete,
    Unknown(String),
}
impl GatewayInferenceInputReasoningItemStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::InProgress => "in_progress",
            Self::Completed => "completed",
            Self::Incomplete => "incomplete",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputReasoningItemStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputReasoningItemStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "in_progress" => Self::InProgress,
            "completed" => Self::Completed,
            "incomplete" => Self::Incomplete,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputReasoningItemStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputReasoningItemStatus([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003856`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputReasoningItemSummaryItem {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputReasoningItemSummaryItemType,
    #[serde(rename = "text")]
    pub text: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputReasoningItemSummaryItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "text"];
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
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("text", &self.text)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputReasoningItemSummaryItem {
    pub fn builder() -> GatewayInferenceInputReasoningItemSummaryItemBuilder {
        GatewayInferenceInputReasoningItemSummaryItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003856";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputReasoningItemSummaryItemBuilder {
    r#type: Option<GatewayInferenceInputReasoningItemSummaryItemType>,
    text: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputReasoningItemSummaryItemBuilder {
    pub fn r#type(mut self, value: GatewayInferenceInputReasoningItemSummaryItemType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn text(mut self, value: String) -> Self {
        self.text = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputReasoningItemSummaryItem> {
        Ok(GatewayInferenceInputReasoningItemSummaryItem {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            text: self
                .text
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputReasoningItemSummaryItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputReasoningItemSummaryItem::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputReasoningItemSummaryItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputReasoningItemSummaryItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputReasoningItemSummaryItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputReasoningItemSummaryItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003858`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputReasoningItemSummaryItemType {
    SummaryText,
}
impl GatewayInferenceInputReasoningItemSummaryItemType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::SummaryText => "summary_text",
        }
    }
}
impl Serialize for GatewayInferenceInputReasoningItemSummaryItemType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputReasoningItemSummaryItemType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "summary_text" => Ok(Self::SummaryText),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputReasoningItemSummaryItemType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputReasoningItemSummaryItemType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003853`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputReasoningItemType {
    Reasoning,
}
impl GatewayInferenceInputReasoningItemType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Reasoning => "reasoning",
        }
    }
}
impl Serialize for GatewayInferenceInputReasoningItemType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputReasoningItemType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "reasoning" => Ok(Self::Reasoning),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputReasoningItemType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputReasoningItemType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003667`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputRefusal {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputRefusalType,
    #[serde(rename = "refusal")]
    pub refusal: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputRefusal {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "refusal"];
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
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("refusal", &self.refusal)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputRefusal {
    pub fn builder() -> GatewayInferenceInputRefusalBuilder {
        GatewayInferenceInputRefusalBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003667";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputRefusalBuilder {
    r#type: Option<GatewayInferenceInputRefusalType>,
    refusal: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputRefusalBuilder {
    pub fn r#type(mut self, value: GatewayInferenceInputRefusalType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn refusal(mut self, value: String) -> Self {
        self.refusal = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputRefusal> {
        Ok(GatewayInferenceInputRefusal {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            refusal: self
                .refusal
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputRefusal> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputRefusal::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputRefusalBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputRefusalBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputRefusal([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003670`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputRefusalType {
    Refusal,
}
impl GatewayInferenceInputRefusalType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Refusal => "refusal",
        }
    }
}
impl Serialize for GatewayInferenceInputRefusalType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputRefusalType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "refusal" => Ok(Self::Refusal),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputRefusalType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputRefusalType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004652`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputRerankDocument {
    Variant1(String),
    Variant2(GatewayInferenceInputRerankDocumentVariant2),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputRerankDocument {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputRerankDocument([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004655`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceInputRerankDocumentVariant2(
    Intersection<GatewayInferenceInputRerankDocumentVariant2Left, GatewayJsonObject>,
);
impl GatewayInferenceInputRerankDocumentVariant2 {
    pub fn new(
        left: GatewayInferenceInputRerankDocumentVariant2Left,
        right: GatewayJsonObject,
    ) -> crate::Result<Self> {
        Intersection::new(left, right).map(Self)
    }
    pub fn left(&self) -> &GatewayInferenceInputRerankDocumentVariant2Left {
        self.0.left()
    }
    pub fn right(&self) -> &GatewayJsonObject {
        self.0.right()
    }
}
impl fmt::Debug for GatewayInferenceInputRerankDocumentVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputRerankDocumentVariant2([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004656`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputRerankDocumentVariant2Left {
    #[serde(rename = "text")]
    pub text: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputRerankDocumentVariant2Left {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["text"];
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
        map.serialize_entry("text", &self.text)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputRerankDocumentVariant2Left {
    pub fn builder() -> GatewayInferenceInputRerankDocumentVariant2LeftBuilder {
        GatewayInferenceInputRerankDocumentVariant2LeftBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004656";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputRerankDocumentVariant2LeftBuilder {
    text: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputRerankDocumentVariant2LeftBuilder {
    pub fn text(mut self, value: String) -> Self {
        self.text = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputRerankDocumentVariant2Left> {
        Ok(GatewayInferenceInputRerankDocumentVariant2Left {
            text: self
                .text
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputRerankDocumentVariant2Left> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputRerankDocumentVariant2Left::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputRerankDocumentVariant2LeftBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputRerankDocumentVariant2LeftBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputRerankDocumentVariant2Left {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputRerankDocumentVariant2Left([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002396`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputResponseFormatJsonObject {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputResponseFormatJsonObjectType,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputResponseFormatJsonObject {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type"];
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
        map.serialize_entry("type", &self.r#type)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputResponseFormatJsonObject {
    pub fn builder() -> GatewayInferenceInputResponseFormatJsonObjectBuilder {
        GatewayInferenceInputResponseFormatJsonObjectBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002396";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputResponseFormatJsonObjectBuilder {
    r#type: Option<GatewayInferenceInputResponseFormatJsonObjectType>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputResponseFormatJsonObjectBuilder {
    pub fn r#type(mut self, value: GatewayInferenceInputResponseFormatJsonObjectType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputResponseFormatJsonObject> {
        Ok(GatewayInferenceInputResponseFormatJsonObject {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputResponseFormatJsonObject> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputResponseFormatJsonObject::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputResponseFormatJsonObjectBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputResponseFormatJsonObjectBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputResponseFormatJsonObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputResponseFormatJsonObject([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002399`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputResponseFormatJsonObjectType {
    JsonObject,
}
impl GatewayInferenceInputResponseFormatJsonObjectType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::JsonObject => "json_object",
        }
    }
}
impl Serialize for GatewayInferenceInputResponseFormatJsonObjectType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputResponseFormatJsonObjectType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "json_object" => Ok(Self::JsonObject),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputResponseFormatJsonObjectType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputResponseFormatJsonObjectType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002380`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputResponseFormatJsonSchema {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputResponseFormatJsonSchemaType,
    #[serde(rename = "json_schema")]
    pub json_schema: GatewayInferenceInputResponseFormatJsonSchemaJsonSchema,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputResponseFormatJsonSchema {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "json_schema"];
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
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("json_schema", &self.json_schema)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputResponseFormatJsonSchema {
    pub fn builder() -> GatewayInferenceInputResponseFormatJsonSchemaBuilder {
        GatewayInferenceInputResponseFormatJsonSchemaBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002380";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputResponseFormatJsonSchemaBuilder {
    r#type: Option<GatewayInferenceInputResponseFormatJsonSchemaType>,
    json_schema: Option<GatewayInferenceInputResponseFormatJsonSchemaJsonSchema>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputResponseFormatJsonSchemaBuilder {
    pub fn r#type(mut self, value: GatewayInferenceInputResponseFormatJsonSchemaType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn json_schema(
        mut self,
        value: GatewayInferenceInputResponseFormatJsonSchemaJsonSchema,
    ) -> Self {
        self.json_schema = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputResponseFormatJsonSchema> {
        Ok(GatewayInferenceInputResponseFormatJsonSchema {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            json_schema: self
                .json_schema
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputResponseFormatJsonSchema> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputResponseFormatJsonSchema::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputResponseFormatJsonSchemaBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputResponseFormatJsonSchemaBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputResponseFormatJsonSchema {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputResponseFormatJsonSchema([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002384`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputResponseFormatJsonSchemaJsonSchema {
    #[serde(rename = "description", default)]
    pub description: Optional<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "schema", default)]
    pub schema: Optional<GatewayInferenceInputResponseFormatJsonSchemaSchema>,
    #[serde(rename = "strict", default)]
    pub strict: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputResponseFormatJsonSchemaJsonSchema {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["description", "name", "schema", "strict"];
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
        map.serialize_entry("name", &self.name)?;
        if !self.schema.is_unset() {
            map.serialize_entry("schema", &self.schema)?;
        }
        if !self.strict.is_unset() {
            map.serialize_entry("strict", &self.strict)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputResponseFormatJsonSchemaJsonSchema {
    pub fn builder() -> GatewayInferenceInputResponseFormatJsonSchemaJsonSchemaBuilder {
        GatewayInferenceInputResponseFormatJsonSchemaJsonSchemaBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002384";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputResponseFormatJsonSchemaJsonSchemaBuilder {
    description: Optional<String>,
    name: Option<String>,
    schema: Optional<GatewayInferenceInputResponseFormatJsonSchemaSchema>,
    strict: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputResponseFormatJsonSchemaJsonSchemaBuilder {
    pub fn description(mut self, value: Optional<String>) -> Self {
        self.description = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn schema(
        mut self,
        value: Optional<GatewayInferenceInputResponseFormatJsonSchemaSchema>,
    ) -> Self {
        self.schema = value;
        self
    }
    pub fn strict(mut self, value: Patch<bool>) -> Self {
        self.strict = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputResponseFormatJsonSchemaJsonSchema> {
        Ok(GatewayInferenceInputResponseFormatJsonSchemaJsonSchema {
            description: self.description,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            schema: self.schema,
            strict: self.strict,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputResponseFormatJsonSchemaJsonSchema> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputResponseFormatJsonSchemaJsonSchema::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputResponseFormatJsonSchemaJsonSchemaBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputResponseFormatJsonSchemaJsonSchemaBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputResponseFormatJsonSchemaJsonSchema {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputResponseFormatJsonSchemaJsonSchema([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002390`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceInputResponseFormatJsonSchemaSchema(
    Intersection<GatewayInferenceInputResponseFormatJsonSchemaSchemaLeft, GatewayJsonObject>,
);
impl GatewayInferenceInputResponseFormatJsonSchemaSchema {
    pub fn new(
        left: GatewayInferenceInputResponseFormatJsonSchemaSchemaLeft,
        right: GatewayJsonObject,
    ) -> crate::Result<Self> {
        Intersection::new(left, right).map(Self)
    }
    pub fn left(&self) -> &GatewayInferenceInputResponseFormatJsonSchemaSchemaLeft {
        self.0.left()
    }
    pub fn right(&self) -> &GatewayJsonObject {
        self.0.right()
    }
}
impl fmt::Debug for GatewayInferenceInputResponseFormatJsonSchemaSchema {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputResponseFormatJsonSchemaSchema([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002392`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputResponseFormatJsonSchemaSchemaLeft {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputResponseFormatJsonSchemaSchemaLeft {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputResponseFormatJsonSchemaSchemaLeft {
    pub fn builder() -> GatewayInferenceInputResponseFormatJsonSchemaSchemaLeftBuilder {
        GatewayInferenceInputResponseFormatJsonSchemaSchemaLeftBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002392";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputResponseFormatJsonSchemaSchemaLeftBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputResponseFormatJsonSchemaSchemaLeftBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputResponseFormatJsonSchemaSchemaLeft> {
        Ok(GatewayInferenceInputResponseFormatJsonSchemaSchemaLeft {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputResponseFormatJsonSchemaSchemaLeft> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputResponseFormatJsonSchemaSchemaLeft::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputResponseFormatJsonSchemaSchemaLeftBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputResponseFormatJsonSchemaSchemaLeftBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputResponseFormatJsonSchemaSchemaLeft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputResponseFormatJsonSchemaSchemaLeft([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002383`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputResponseFormatJsonSchemaType {
    JsonSchema,
}
impl GatewayInferenceInputResponseFormatJsonSchemaType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::JsonSchema => "json_schema",
        }
    }
}
impl Serialize for GatewayInferenceInputResponseFormatJsonSchemaType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputResponseFormatJsonSchemaType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "json_schema" => Ok(Self::JsonSchema),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputResponseFormatJsonSchemaType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputResponseFormatJsonSchemaType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002376`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputResponseFormatText {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputResponseFormatTextType,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputResponseFormatText {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type"];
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
        map.serialize_entry("type", &self.r#type)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputResponseFormatText {
    pub fn builder() -> GatewayInferenceInputResponseFormatTextBuilder {
        GatewayInferenceInputResponseFormatTextBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002376";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputResponseFormatTextBuilder {
    r#type: Option<GatewayInferenceInputResponseFormatTextType>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputResponseFormatTextBuilder {
    pub fn r#type(mut self, value: GatewayInferenceInputResponseFormatTextType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputResponseFormatText> {
        Ok(GatewayInferenceInputResponseFormatText {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputResponseFormatText> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputResponseFormatText::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputResponseFormatTextBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputResponseFormatTextBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputResponseFormatText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputResponseFormatText([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002379`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputResponseFormatTextType {
    Text,
}
impl GatewayInferenceInputResponseFormatTextType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Text => "text",
        }
    }
}
impl Serialize for GatewayInferenceInputResponseFormatTextType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputResponseFormatTextType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "text" => Ok(Self::Text),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputResponseFormatTextType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputResponseFormatTextType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003759`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputScreenshot {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputScreenshotType,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputScreenshot {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type"];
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
        map.serialize_entry("type", &self.r#type)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputScreenshot {
    pub fn builder() -> GatewayInferenceInputScreenshotBuilder {
        GatewayInferenceInputScreenshotBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003759";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputScreenshotBuilder {
    r#type: Option<GatewayInferenceInputScreenshotType>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputScreenshotBuilder {
    pub fn r#type(mut self, value: GatewayInferenceInputScreenshotType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputScreenshot> {
        Ok(GatewayInferenceInputScreenshot {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputScreenshot> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputScreenshot::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputScreenshotBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputScreenshotBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputScreenshot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputScreenshot([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003762`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputScreenshotType {
    Screenshot,
}
impl GatewayInferenceInputScreenshotType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Screenshot => "screenshot",
        }
    }
}
impl Serialize for GatewayInferenceInputScreenshotType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputScreenshotType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "screenshot" => Ok(Self::Screenshot),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputScreenshotType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputScreenshotType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003763`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputScroll {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputScrollType,
    #[serde(rename = "x")]
    pub x: FiniteNumber,
    #[serde(rename = "y")]
    pub y: FiniteNumber,
    #[serde(rename = "scroll_x")]
    pub scroll_x: FiniteNumber,
    #[serde(rename = "scroll_y")]
    pub scroll_y: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputScroll {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "x", "y", "scroll_x", "scroll_y"];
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
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("x", &self.x)?;
        map.serialize_entry("y", &self.y)?;
        map.serialize_entry("scroll_x", &self.scroll_x)?;
        map.serialize_entry("scroll_y", &self.scroll_y)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputScroll {
    pub fn builder() -> GatewayInferenceInputScrollBuilder {
        GatewayInferenceInputScrollBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003763";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputScrollBuilder {
    r#type: Option<GatewayInferenceInputScrollType>,
    x: Option<FiniteNumber>,
    y: Option<FiniteNumber>,
    scroll_x: Option<FiniteNumber>,
    scroll_y: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputScrollBuilder {
    pub fn r#type(mut self, value: GatewayInferenceInputScrollType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn x(mut self, value: FiniteNumber) -> Self {
        self.x = Some(value);
        self
    }
    pub fn y(mut self, value: FiniteNumber) -> Self {
        self.y = Some(value);
        self
    }
    pub fn scroll_x(mut self, value: FiniteNumber) -> Self {
        self.scroll_x = Some(value);
        self
    }
    pub fn scroll_y(mut self, value: FiniteNumber) -> Self {
        self.scroll_y = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputScroll> {
        Ok(GatewayInferenceInputScroll {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            x: self
                .x
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            y: self
                .y
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            scroll_x: self
                .scroll_x
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            scroll_y: self
                .scroll_y
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputScroll> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputScroll::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputScrollBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputScrollBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputScroll {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputScroll([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003766`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputScrollType {
    Scroll,
}
impl GatewayInferenceInputScrollType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Scroll => "scroll",
        }
    }
}
impl Serialize for GatewayInferenceInputScrollType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputScrollType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "scroll" => Ok(Self::Scroll),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputScrollType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputScrollType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005457`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputStaticChunkingStrategy {
    #[serde(rename = "max_chunk_size_tokens")]
    pub max_chunk_size_tokens: FiniteNumber,
    #[serde(rename = "chunk_overlap_tokens")]
    pub chunk_overlap_tokens: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputStaticChunkingStrategy {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["max_chunk_size_tokens", "chunk_overlap_tokens"];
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
        map.serialize_entry("max_chunk_size_tokens", &self.max_chunk_size_tokens)?;
        map.serialize_entry("chunk_overlap_tokens", &self.chunk_overlap_tokens)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputStaticChunkingStrategy {
    pub fn builder() -> GatewayInferenceInputStaticChunkingStrategyBuilder {
        GatewayInferenceInputStaticChunkingStrategyBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005457";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputStaticChunkingStrategyBuilder {
    max_chunk_size_tokens: Option<FiniteNumber>,
    chunk_overlap_tokens: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputStaticChunkingStrategyBuilder {
    pub fn max_chunk_size_tokens(mut self, value: FiniteNumber) -> Self {
        self.max_chunk_size_tokens = Some(value);
        self
    }
    pub fn chunk_overlap_tokens(mut self, value: FiniteNumber) -> Self {
        self.chunk_overlap_tokens = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputStaticChunkingStrategy> {
        Ok(GatewayInferenceInputStaticChunkingStrategy {
            max_chunk_size_tokens: self
                .max_chunk_size_tokens
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            chunk_overlap_tokens: self
                .chunk_overlap_tokens
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputStaticChunkingStrategy> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputStaticChunkingStrategy::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputStaticChunkingStrategyBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputStaticChunkingStrategyBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputStaticChunkingStrategy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputStaticChunkingStrategy([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005453`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputStaticChunkingStrategyRequestParam {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputStaticChunkingStrategyRequestParamType,
    #[serde(rename = "static")]
    pub r#static: GatewayInferenceInputStaticChunkingStrategy,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputStaticChunkingStrategyRequestParam {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "static"];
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
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("static", &self.r#static)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputStaticChunkingStrategyRequestParam {
    pub fn builder() -> GatewayInferenceInputStaticChunkingStrategyRequestParamBuilder {
        GatewayInferenceInputStaticChunkingStrategyRequestParamBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005453";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputStaticChunkingStrategyRequestParamBuilder {
    r#type: Option<GatewayInferenceInputStaticChunkingStrategyRequestParamType>,
    r#static: Option<GatewayInferenceInputStaticChunkingStrategy>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputStaticChunkingStrategyRequestParamBuilder {
    pub fn r#type(
        mut self,
        value: GatewayInferenceInputStaticChunkingStrategyRequestParamType,
    ) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn r#static(mut self, value: GatewayInferenceInputStaticChunkingStrategy) -> Self {
        self.r#static = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputStaticChunkingStrategyRequestParam> {
        Ok(GatewayInferenceInputStaticChunkingStrategyRequestParam {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#static: self
                .r#static
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputStaticChunkingStrategyRequestParam> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputStaticChunkingStrategyRequestParam::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputStaticChunkingStrategyRequestParamBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputStaticChunkingStrategyRequestParamBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputStaticChunkingStrategyRequestParam {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputStaticChunkingStrategyRequestParam([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005456`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputStaticChunkingStrategyRequestParamType {
    Static,
}
impl GatewayInferenceInputStaticChunkingStrategyRequestParamType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Static => "static",
        }
    }
}
impl Serialize for GatewayInferenceInputStaticChunkingStrategyRequestParamType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputStaticChunkingStrategyRequestParamType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "static" => Ok(Self::Static),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputStaticChunkingStrategyRequestParamType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputStaticChunkingStrategyRequestParamType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005298`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputText {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputTextType,
    #[serde(rename = "text")]
    pub text: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputText {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "text"];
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
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("text", &self.text)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputText {
    pub fn builder() -> GatewayInferenceInputTextBuilder {
        GatewayInferenceInputTextBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005298";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputTextBuilder {
    r#type: Option<GatewayInferenceInputTextType>,
    text: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputTextBuilder {
    pub fn r#type(mut self, value: GatewayInferenceInputTextType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn text(mut self, value: String) -> Self {
        self.text = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputText> {
        Ok(GatewayInferenceInputText {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            text: self
                .text
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputText> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputText::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputTextBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputTextBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputText([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003431`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputTextResponseFormatConfiguration {
    Variant1(GatewayInferenceInputResponseFormatText),
    Variant2(GatewayInferenceInputTextResponseFormatJsonSchema),
    Variant3(GatewayInferenceInputResponseFormatJsonObject),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputTextResponseFormatConfiguration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputTextResponseFormatConfiguration([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003433`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputTextResponseFormatJsonSchema {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputTextResponseFormatJsonSchemaType,
    #[serde(rename = "description", default)]
    pub description: Optional<String>,
    #[serde(rename = "name", default)]
    pub name: Optional<String>,
    #[serde(rename = "schema")]
    pub schema: GatewayInferenceInputResponseFormatJsonSchemaSchema,
    #[serde(rename = "strict", default)]
    pub strict: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputTextResponseFormatJsonSchema {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "description", "name", "schema", "strict"];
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
        map.serialize_entry("type", &self.r#type)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        map.serialize_entry("schema", &self.schema)?;
        if !self.strict.is_unset() {
            map.serialize_entry("strict", &self.strict)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputTextResponseFormatJsonSchema {
    pub fn builder() -> GatewayInferenceInputTextResponseFormatJsonSchemaBuilder {
        GatewayInferenceInputTextResponseFormatJsonSchemaBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003433";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputTextResponseFormatJsonSchemaBuilder {
    r#type: Option<GatewayInferenceInputTextResponseFormatJsonSchemaType>,
    description: Optional<String>,
    name: Optional<String>,
    schema: Option<GatewayInferenceInputResponseFormatJsonSchemaSchema>,
    strict: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputTextResponseFormatJsonSchemaBuilder {
    pub fn r#type(mut self, value: GatewayInferenceInputTextResponseFormatJsonSchemaType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn description(mut self, value: Optional<String>) -> Self {
        self.description = value;
        self
    }
    pub fn name(mut self, value: Optional<String>) -> Self {
        self.name = value;
        self
    }
    pub fn schema(mut self, value: GatewayInferenceInputResponseFormatJsonSchemaSchema) -> Self {
        self.schema = Some(value);
        self
    }
    pub fn strict(mut self, value: Patch<bool>) -> Self {
        self.strict = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputTextResponseFormatJsonSchema> {
        Ok(GatewayInferenceInputTextResponseFormatJsonSchema {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            name: self.name,
            schema: self
                .schema
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            strict: self.strict,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputTextResponseFormatJsonSchema> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputTextResponseFormatJsonSchema::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputTextResponseFormatJsonSchemaBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputTextResponseFormatJsonSchemaBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputTextResponseFormatJsonSchema {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputTextResponseFormatJsonSchema([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003436`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputTextResponseFormatJsonSchemaType {
    JsonSchema,
}
impl GatewayInferenceInputTextResponseFormatJsonSchemaType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::JsonSchema => "json_schema",
        }
    }
}
impl Serialize for GatewayInferenceInputTextResponseFormatJsonSchemaType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputTextResponseFormatJsonSchemaType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "json_schema" => Ok(Self::JsonSchema),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputTextResponseFormatJsonSchemaType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputTextResponseFormatJsonSchemaType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005301`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputTextType {
    InputText,
}
impl GatewayInferenceInputTextType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::InputText => "input_text",
        }
    }
}
impl Serialize for GatewayInferenceInputTextType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputTextType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "input_text" => Ok(Self::InputText),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputTextType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputTextType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003446`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputTool {
    Variant1(GatewayInferenceInputFileSearchTool),
    Variant2(GatewayInferenceInputFunctionTool),
    Variant3(GatewayInferenceInputComputerTool),
    Variant4(GatewayInferenceInputWebSearchTool),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputTool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputTool([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003554`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputToolChoiceFunction {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputToolChoiceFunctionType,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputToolChoiceFunction {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "name"];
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
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("name", &self.name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputToolChoiceFunction {
    pub fn builder() -> GatewayInferenceInputToolChoiceFunctionBuilder {
        GatewayInferenceInputToolChoiceFunctionBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003554";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputToolChoiceFunctionBuilder {
    r#type: Option<GatewayInferenceInputToolChoiceFunctionType>,
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputToolChoiceFunctionBuilder {
    pub fn r#type(mut self, value: GatewayInferenceInputToolChoiceFunctionType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputToolChoiceFunction> {
        Ok(GatewayInferenceInputToolChoiceFunction {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputToolChoiceFunction> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputToolChoiceFunction::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputToolChoiceFunctionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputToolChoiceFunctionBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputToolChoiceFunction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputToolChoiceFunction([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003557`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputToolChoiceFunctionType {
    Function,
}
impl GatewayInferenceInputToolChoiceFunctionType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Function => "function",
        }
    }
}
impl Serialize for GatewayInferenceInputToolChoiceFunctionType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputToolChoiceFunctionType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "function" => Ok(Self::Function),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputToolChoiceFunctionType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputToolChoiceFunctionType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003541`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputToolChoiceOptions {
    None,
    Auto,
    Required,
    Unknown(String),
}
impl GatewayInferenceInputToolChoiceOptions {
    pub fn as_str(&self) -> &str {
        match self {
            Self::None => "none",
            Self::Auto => "auto",
            Self::Required => "required",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputToolChoiceOptions {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputToolChoiceOptions {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "none" => Self::None,
            "auto" => Self::Auto,
            "required" => Self::Required,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputToolChoiceOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputToolChoiceOptions([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003546`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputToolChoiceTypes {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputToolChoiceTypesType,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputToolChoiceTypes {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type"];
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
        map.serialize_entry("type", &self.r#type)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputToolChoiceTypes {
    pub fn builder() -> GatewayInferenceInputToolChoiceTypesBuilder {
        GatewayInferenceInputToolChoiceTypesBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003546";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputToolChoiceTypesBuilder {
    r#type: Option<GatewayInferenceInputToolChoiceTypesType>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputToolChoiceTypesBuilder {
    pub fn r#type(mut self, value: GatewayInferenceInputToolChoiceTypesType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputToolChoiceTypes> {
        Ok(GatewayInferenceInputToolChoiceTypes {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputToolChoiceTypes> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputToolChoiceTypes::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputToolChoiceTypesBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputToolChoiceTypesBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputToolChoiceTypes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputToolChoiceTypes([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003549`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputToolChoiceTypesType {
    FileSearch,
    WebSearchPreview,
    ComputerUsePreview,
    WebSearchPreview20250311,
    Unknown(String),
}
impl GatewayInferenceInputToolChoiceTypesType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::FileSearch => "file_search",
            Self::WebSearchPreview => "web_search_preview",
            Self::ComputerUsePreview => "computer_use_preview",
            Self::WebSearchPreview20250311 => "web_search_preview_2025_03_11",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputToolChoiceTypesType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputToolChoiceTypesType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "file_search" => Self::FileSearch,
            "web_search_preview" => Self::WebSearchPreview,
            "computer_use_preview" => Self::ComputerUsePreview,
            "web_search_preview_2025_03_11" => Self::WebSearchPreview20250311,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputToolChoiceTypesType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputToolChoiceTypesType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003771`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputType {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputTypeType,
    #[serde(rename = "text")]
    pub text: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputType {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "text"];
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
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("text", &self.text)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputType {
    pub fn builder() -> GatewayInferenceInputTypeBuilder {
        GatewayInferenceInputTypeBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003771";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputTypeBuilder {
    r#type: Option<GatewayInferenceInputTypeType>,
    text: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputTypeBuilder {
    pub fn r#type(mut self, value: GatewayInferenceInputTypeType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn text(mut self, value: String) -> Self {
        self.text = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputType> {
        Ok(GatewayInferenceInputType {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            text: self
                .text
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputType> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputType::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputTypeBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputTypeBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003774`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputTypeType {
    Type,
}
impl GatewayInferenceInputTypeType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Type => "type",
        }
    }
}
impl Serialize for GatewayInferenceInputTypeType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputTypeType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "type" => Ok(Self::Type),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputTypeType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputTypeType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005466`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputUpdateVectorStoreRequest {
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "expires_after", default)]
    pub expires_after: Patch<GatewayInferenceInputVectorStoreExpirationAfter>,
    #[serde(rename = "metadata", default)]
    pub metadata: Patch<GatewayInferenceInputUpdateVectorStoreRequestMetadata>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputUpdateVectorStoreRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "expires_after", "metadata"];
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
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.expires_after.is_unset() {
            map.serialize_entry("expires_after", &self.expires_after)?;
        }
        if !self.metadata.is_unset() {
            map.serialize_entry("metadata", &self.metadata)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputUpdateVectorStoreRequest {
    pub fn builder() -> GatewayInferenceInputUpdateVectorStoreRequestBuilder {
        GatewayInferenceInputUpdateVectorStoreRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005466";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputUpdateVectorStoreRequestBuilder {
    name: Patch<String>,
    expires_after: Patch<GatewayInferenceInputVectorStoreExpirationAfter>,
    metadata: Patch<GatewayInferenceInputUpdateVectorStoreRequestMetadata>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputUpdateVectorStoreRequestBuilder {
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn expires_after(
        mut self,
        value: Patch<GatewayInferenceInputVectorStoreExpirationAfter>,
    ) -> Self {
        self.expires_after = value;
        self
    }
    pub fn metadata(
        mut self,
        value: Patch<GatewayInferenceInputUpdateVectorStoreRequestMetadata>,
    ) -> Self {
        self.metadata = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputUpdateVectorStoreRequest> {
        Ok(GatewayInferenceInputUpdateVectorStoreRequest {
            name: self.name,
            expires_after: self.expires_after,
            metadata: self.metadata,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputUpdateVectorStoreRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputUpdateVectorStoreRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputUpdateVectorStoreRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputUpdateVectorStoreRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputUpdateVectorStoreRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputUpdateVectorStoreRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005476`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceInputUpdateVectorStoreRequestMetadata(
    Intersection<GatewayInferenceInputUpdateVectorStoreRequestMetadataLeft, GatewayJsonObject>,
);
impl GatewayInferenceInputUpdateVectorStoreRequestMetadata {
    pub fn new(
        left: GatewayInferenceInputUpdateVectorStoreRequestMetadataLeft,
        right: GatewayJsonObject,
    ) -> crate::Result<Self> {
        Intersection::new(left, right).map(Self)
    }
    pub fn left(&self) -> &GatewayInferenceInputUpdateVectorStoreRequestMetadataLeft {
        self.0.left()
    }
    pub fn right(&self) -> &GatewayJsonObject {
        self.0.right()
    }
}
impl fmt::Debug for GatewayInferenceInputUpdateVectorStoreRequestMetadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputUpdateVectorStoreRequestMetadata([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005477`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputUpdateVectorStoreRequestMetadataLeft {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputUpdateVectorStoreRequestMetadataLeft {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputUpdateVectorStoreRequestMetadataLeft {
    pub fn builder() -> GatewayInferenceInputUpdateVectorStoreRequestMetadataLeftBuilder {
        GatewayInferenceInputUpdateVectorStoreRequestMetadataLeftBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005477";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputUpdateVectorStoreRequestMetadataLeftBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputUpdateVectorStoreRequestMetadataLeftBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputUpdateVectorStoreRequestMetadataLeft> {
        Ok(GatewayInferenceInputUpdateVectorStoreRequestMetadataLeft {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputUpdateVectorStoreRequestMetadataLeft> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputUpdateVectorStoreRequestMetadataLeft::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputUpdateVectorStoreRequestMetadataLeftBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputUpdateVectorStoreRequestMetadataLeftBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputUpdateVectorStoreRequestMetadataLeft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputUpdateVectorStoreRequestMetadataLeft([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003653`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputUrlCitation {
    #[serde(rename = "url")]
    pub url: String,
    #[serde(rename = "title")]
    pub title: String,
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputUrlCitationType,
    #[serde(rename = "start_index")]
    pub start_index: FiniteNumber,
    #[serde(rename = "end_index")]
    pub end_index: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputUrlCitation {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["url", "title", "type", "start_index", "end_index"];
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
        map.serialize_entry("title", &self.title)?;
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("start_index", &self.start_index)?;
        map.serialize_entry("end_index", &self.end_index)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputUrlCitation {
    pub fn builder() -> GatewayInferenceInputUrlCitationBuilder {
        GatewayInferenceInputUrlCitationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003653";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputUrlCitationBuilder {
    url: Option<String>,
    title: Option<String>,
    r#type: Option<GatewayInferenceInputUrlCitationType>,
    start_index: Option<FiniteNumber>,
    end_index: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputUrlCitationBuilder {
    pub fn url(mut self, value: String) -> Self {
        self.url = Some(value);
        self
    }
    pub fn title(mut self, value: String) -> Self {
        self.title = Some(value);
        self
    }
    pub fn r#type(mut self, value: GatewayInferenceInputUrlCitationType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn start_index(mut self, value: FiniteNumber) -> Self {
        self.start_index = Some(value);
        self
    }
    pub fn end_index(mut self, value: FiniteNumber) -> Self {
        self.end_index = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputUrlCitation> {
        Ok(GatewayInferenceInputUrlCitation {
            url: self
                .url
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            title: self
                .title
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            start_index: self
                .start_index
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            end_index: self
                .end_index
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputUrlCitation> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputUrlCitation::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputUrlCitationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputUrlCitationBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputUrlCitation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputUrlCitation([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003658`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputUrlCitationType {
    UrlCitation,
}
impl GatewayInferenceInputUrlCitationType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::UrlCitation => "url_citation",
        }
    }
}
impl Serialize for GatewayInferenceInputUrlCitationType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputUrlCitationType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "url_citation" => Ok(Self::UrlCitation),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputUrlCitationType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputUrlCitationType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005442`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputVectorStoreExpirationAfter {
    #[serde(rename = "anchor")]
    pub anchor: GatewayInferenceInputVectorStoreExpirationAfterAnchor,
    #[serde(rename = "days")]
    pub days: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputVectorStoreExpirationAfter {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["anchor", "days"];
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
        map.serialize_entry("anchor", &self.anchor)?;
        map.serialize_entry("days", &self.days)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputVectorStoreExpirationAfter {
    pub fn builder() -> GatewayInferenceInputVectorStoreExpirationAfterBuilder {
        GatewayInferenceInputVectorStoreExpirationAfterBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005442";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputVectorStoreExpirationAfterBuilder {
    anchor: Option<GatewayInferenceInputVectorStoreExpirationAfterAnchor>,
    days: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputVectorStoreExpirationAfterBuilder {
    pub fn anchor(mut self, value: GatewayInferenceInputVectorStoreExpirationAfterAnchor) -> Self {
        self.anchor = Some(value);
        self
    }
    pub fn days(mut self, value: FiniteNumber) -> Self {
        self.days = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputVectorStoreExpirationAfter> {
        Ok(GatewayInferenceInputVectorStoreExpirationAfter {
            anchor: self
                .anchor
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            days: self
                .days
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputVectorStoreExpirationAfter> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputVectorStoreExpirationAfter::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputVectorStoreExpirationAfterBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputVectorStoreExpirationAfterBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputVectorStoreExpirationAfter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputVectorStoreExpirationAfter([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005445`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputVectorStoreExpirationAfterAnchor {
    LastActiveAt,
}
impl GatewayInferenceInputVectorStoreExpirationAfterAnchor {
    pub fn as_str(&self) -> &str {
        match self {
            Self::LastActiveAt => "last_active_at",
        }
    }
}
impl Serialize for GatewayInferenceInputVectorStoreExpirationAfterAnchor {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputVectorStoreExpirationAfterAnchor {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "last_active_at" => Ok(Self::LastActiveAt),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputVectorStoreExpirationAfterAnchor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputVectorStoreExpirationAfterAnchor([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003701`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceInputVectorStoreFileAttributes(
    Nullable<GatewayInferenceInputVectorStoreFileAttributesValueValue>,
);
impl GatewayInferenceInputVectorStoreFileAttributes {
    pub fn new(value: Nullable<GatewayInferenceInputVectorStoreFileAttributesValueValue>) -> Self {
        Self(value)
    }
    pub fn as_inner(&self) -> &Nullable<GatewayInferenceInputVectorStoreFileAttributesValueValue> {
        &self.0
    }
    pub fn into_inner(self) -> Nullable<GatewayInferenceInputVectorStoreFileAttributesValueValue> {
        self.0
    }
}
impl fmt::Debug for GatewayInferenceInputVectorStoreFileAttributes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputVectorStoreFileAttributes([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003703`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceInputVectorStoreFileAttributesValueValue(
    Intersection<GatewayInferenceInputVectorStoreFileAttributesValueValueLeft, GatewayJsonObject>,
);
impl GatewayInferenceInputVectorStoreFileAttributesValueValue {
    pub fn new(
        left: GatewayInferenceInputVectorStoreFileAttributesValueValueLeft,
        right: GatewayJsonObject,
    ) -> crate::Result<Self> {
        Intersection::new(left, right).map(Self)
    }
    pub fn left(&self) -> &GatewayInferenceInputVectorStoreFileAttributesValueValueLeft {
        self.0.left()
    }
    pub fn right(&self) -> &GatewayJsonObject {
        self.0.right()
    }
}
impl fmt::Debug for GatewayInferenceInputVectorStoreFileAttributesValueValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputVectorStoreFileAttributesValueValue([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003704`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputVectorStoreFileAttributesValueValueLeft {
    #[serde(flatten)]
    pub extensions: Extensions<
        OpenValue<GatewayInferenceInputVectorStoreFileAttributesValueValueLeftAdditionalValue>,
    >,
}
impl Serialize for GatewayInferenceInputVectorStoreFileAttributesValueValueLeft {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputVectorStoreFileAttributesValueValueLeft {
    pub fn builder() -> GatewayInferenceInputVectorStoreFileAttributesValueValueLeftBuilder {
        GatewayInferenceInputVectorStoreFileAttributesValueValueLeftBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003704";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputVectorStoreFileAttributesValueValueLeftBuilder {
    extensions: Extensions<
        OpenValue<GatewayInferenceInputVectorStoreFileAttributesValueValueLeftAdditionalValue>,
    >,
}
impl GatewayInferenceInputVectorStoreFileAttributesValueValueLeftBuilder {
    pub fn extension(
        mut self,
        key: impl Into<String>,
        value: OpenValue<
            GatewayInferenceInputVectorStoreFileAttributesValueValueLeftAdditionalValue,
        >,
    ) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceInputVectorStoreFileAttributesValueValueLeft> {
        Ok(
            GatewayInferenceInputVectorStoreFileAttributesValueValueLeft {
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputVectorStoreFileAttributesValueValueLeft> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputVectorStoreFileAttributesValueValueLeft::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputVectorStoreFileAttributesValueValueLeftBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceInputVectorStoreFileAttributesValueValueLeftBuilder([REDACTED])",
        )
    }
}
impl fmt::Debug for GatewayInferenceInputVectorStoreFileAttributesValueValueLeft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputVectorStoreFileAttributesValueValueLeft([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003705`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceInputVectorStoreFileAttributesValueValueLeftAdditionalValue {
    Variant1(String),
    Variant2(GatewayInferenceInputVectorStoreFileAttributesValueValueLeftAdditionalValueVariant2),
    Variant3(bool),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceInputVectorStoreFileAttributesValueValueLeftAdditionalValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputVectorStoreFileAttributesValueValueLeftAdditionalValue([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003707`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize)]
#[serde(transparent)]
pub struct GatewayInferenceInputVectorStoreFileAttributesValueValueLeftAdditionalValueVariant2(
    FiniteNumber,
);
impl GatewayInferenceInputVectorStoreFileAttributesValueValueLeftAdditionalValueVariant2 {
    pub fn new(value: FiniteNumber) -> crate::Result<Self> {
        crate::validation::parse(
            "s003707",
            serde_json::to_value(&value)
                .map_err(|_| crate::Error::new(crate::ErrorKind::Validation))?,
            crate::validation::Mode::Response,
        )?;
        Ok(Self(value))
    }
    pub fn as_inner(&self) -> &FiniteNumber {
        &self.0
    }
    pub fn into_inner(self) -> FiniteNumber {
        self.0
    }
}
impl<'de> Deserialize<'de>
    for GatewayInferenceInputVectorStoreFileAttributesValueValueLeftAdditionalValueVariant2
{
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = FiniteNumber::deserialize(d)?;
        Self::new(value).map_err(|_| serde::de::Error::custom("number contract mismatch"))
    }
}
impl fmt::Debug
    for GatewayInferenceInputVectorStoreFileAttributesValueValueLeftAdditionalValueVariant2
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputVectorStoreFileAttributesValueValueLeftAdditionalValueVariant2([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005649`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputVertexBatchJob {
    #[serde(rename = "input_file_id")]
    pub input_file_id: String,
    #[serde(rename = "completion_window")]
    pub completion_window: GatewayInferenceInputVertexBatchJobCompletionWindow,
    #[serde(rename = "endpoint")]
    pub endpoint: GatewayInferenceInputVertexBatchJobEndpoint,
    #[serde(rename = "metadata", default)]
    pub metadata: Patch<GatewayInferenceInputVertexBatchJobMetadata>,
    #[serde(rename = "job_name", default)]
    pub job_name: Optional<String>,
    #[serde(rename = "output_data_config", default)]
    pub output_data_config: Optional<String>,
    #[serde(rename = "model")]
    pub model: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputVertexBatchJob {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "input_file_id",
            "completion_window",
            "endpoint",
            "metadata",
            "job_name",
            "output_data_config",
            "model",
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
        map.serialize_entry("input_file_id", &self.input_file_id)?;
        map.serialize_entry("completion_window", &self.completion_window)?;
        map.serialize_entry("endpoint", &self.endpoint)?;
        if !self.metadata.is_unset() {
            map.serialize_entry("metadata", &self.metadata)?;
        }
        if !self.job_name.is_unset() {
            map.serialize_entry("job_name", &self.job_name)?;
        }
        if !self.output_data_config.is_unset() {
            map.serialize_entry("output_data_config", &self.output_data_config)?;
        }
        map.serialize_entry("model", &self.model)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputVertexBatchJob {
    pub fn builder() -> GatewayInferenceInputVertexBatchJobBuilder {
        GatewayInferenceInputVertexBatchJobBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005649";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputVertexBatchJobBuilder {
    input_file_id: Option<String>,
    completion_window: Option<GatewayInferenceInputVertexBatchJobCompletionWindow>,
    endpoint: Option<GatewayInferenceInputVertexBatchJobEndpoint>,
    metadata: Patch<GatewayInferenceInputVertexBatchJobMetadata>,
    job_name: Optional<String>,
    output_data_config: Optional<String>,
    model: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputVertexBatchJobBuilder {
    pub fn input_file_id(mut self, value: String) -> Self {
        self.input_file_id = Some(value);
        self
    }
    pub fn completion_window(
        mut self,
        value: GatewayInferenceInputVertexBatchJobCompletionWindow,
    ) -> Self {
        self.completion_window = Some(value);
        self
    }
    pub fn endpoint(mut self, value: GatewayInferenceInputVertexBatchJobEndpoint) -> Self {
        self.endpoint = Some(value);
        self
    }
    pub fn metadata(mut self, value: Patch<GatewayInferenceInputVertexBatchJobMetadata>) -> Self {
        self.metadata = value;
        self
    }
    pub fn job_name(mut self, value: Optional<String>) -> Self {
        self.job_name = value;
        self
    }
    pub fn output_data_config(mut self, value: Optional<String>) -> Self {
        self.output_data_config = value;
        self
    }
    pub fn model(mut self, value: String) -> Self {
        self.model = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputVertexBatchJob> {
        Ok(GatewayInferenceInputVertexBatchJob {
            input_file_id: self
                .input_file_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            completion_window: self
                .completion_window
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            endpoint: self
                .endpoint
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            metadata: self.metadata,
            job_name: self.job_name,
            output_data_config: self.output_data_config,
            model: self
                .model
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputVertexBatchJob> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputVertexBatchJob::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputVertexBatchJobBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputVertexBatchJobBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputVertexBatchJob {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputVertexBatchJob([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005653`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputVertexBatchJobCompletionWindow {
    Immediate,
    Model24h,
    Unknown(String),
}
impl GatewayInferenceInputVertexBatchJobCompletionWindow {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Immediate => "immediate",
            Self::Model24h => "24h",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputVertexBatchJobCompletionWindow {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputVertexBatchJobCompletionWindow {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "immediate" => Self::Immediate,
            "24h" => Self::Model24h,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputVertexBatchJobCompletionWindow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputVertexBatchJobCompletionWindow([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005656`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputVertexBatchJobEndpoint {
    V1ChatCompletions,
    V1Completions,
    V1Embeddings,
    Unknown(String),
}
impl GatewayInferenceInputVertexBatchJobEndpoint {
    pub fn as_str(&self) -> &str {
        match self {
            Self::V1ChatCompletions => "/v1/chat/completions",
            Self::V1Completions => "/v1/completions",
            Self::V1Embeddings => "/v1/embeddings",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputVertexBatchJobEndpoint {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputVertexBatchJobEndpoint {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "/v1/chat/completions" => Self::V1ChatCompletions,
            "/v1/completions" => Self::V1Completions,
            "/v1/embeddings" => Self::V1Embeddings,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputVertexBatchJobEndpoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputVertexBatchJobEndpoint([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005662`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceInputVertexBatchJobMetadata(
    Intersection<GatewayInferenceInputVertexBatchJobMetadataLeft, GatewayJsonObject>,
);
impl GatewayInferenceInputVertexBatchJobMetadata {
    pub fn new(
        left: GatewayInferenceInputVertexBatchJobMetadataLeft,
        right: GatewayJsonObject,
    ) -> crate::Result<Self> {
        Intersection::new(left, right).map(Self)
    }
    pub fn left(&self) -> &GatewayInferenceInputVertexBatchJobMetadataLeft {
        self.0.left()
    }
    pub fn right(&self) -> &GatewayJsonObject {
        self.0.right()
    }
}
impl fmt::Debug for GatewayInferenceInputVertexBatchJobMetadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputVertexBatchJobMetadata([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005663`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputVertexBatchJobMetadataLeft {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputVertexBatchJobMetadataLeft {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputVertexBatchJobMetadataLeft {
    pub fn builder() -> GatewayInferenceInputVertexBatchJobMetadataLeftBuilder {
        GatewayInferenceInputVertexBatchJobMetadataLeftBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005663";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputVertexBatchJobMetadataLeftBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputVertexBatchJobMetadataLeftBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputVertexBatchJobMetadataLeft> {
        Ok(GatewayInferenceInputVertexBatchJobMetadataLeft {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputVertexBatchJobMetadataLeft> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputVertexBatchJobMetadataLeft::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputVertexBatchJobMetadataLeftBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputVertexBatchJobMetadataLeftBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputVertexBatchJobMetadataLeft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputVertexBatchJobMetadataLeft([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003776`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputWait {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputWaitType,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputWait {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type"];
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
        map.serialize_entry("type", &self.r#type)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputWait {
    pub fn builder() -> GatewayInferenceInputWaitBuilder {
        GatewayInferenceInputWaitBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003776";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputWaitBuilder {
    r#type: Option<GatewayInferenceInputWaitType>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputWaitBuilder {
    pub fn r#type(mut self, value: GatewayInferenceInputWaitType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputWait> {
        Ok(GatewayInferenceInputWait {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputWait> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputWait::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputWaitBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputWaitBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputWait {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputWait([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003779`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputWaitType {
    Wait,
}
impl GatewayInferenceInputWaitType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Wait => "wait",
        }
    }
}
impl Serialize for GatewayInferenceInputWaitType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputWaitType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "wait" => Ok(Self::Wait),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputWaitType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputWaitType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003534`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputWebSearchContextSize {
    Low,
    Medium,
    High,
    Unknown(String),
}
impl GatewayInferenceInputWebSearchContextSize {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputWebSearchContextSize {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputWebSearchContextSize {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "low" => Self::Low,
            "medium" => Self::Medium,
            "high" => Self::High,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputWebSearchContextSize {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputWebSearchContextSize([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003514`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputWebSearchTool {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputWebSearchToolType,
    #[serde(rename = "user_location", default)]
    pub user_location: Patch<GatewayInferenceInputWebSearchToolUserLocation>,
    #[serde(rename = "search_context_size", default)]
    pub search_context_size: Optional<GatewayInferenceInputWebSearchContextSize>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputWebSearchTool {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "user_location", "search_context_size"];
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
        map.serialize_entry("type", &self.r#type)?;
        if !self.user_location.is_unset() {
            map.serialize_entry("user_location", &self.user_location)?;
        }
        if !self.search_context_size.is_unset() {
            map.serialize_entry("search_context_size", &self.search_context_size)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputWebSearchTool {
    pub fn builder() -> GatewayInferenceInputWebSearchToolBuilder {
        GatewayInferenceInputWebSearchToolBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003514";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputWebSearchToolBuilder {
    r#type: Option<GatewayInferenceInputWebSearchToolType>,
    user_location: Patch<GatewayInferenceInputWebSearchToolUserLocation>,
    search_context_size: Optional<GatewayInferenceInputWebSearchContextSize>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputWebSearchToolBuilder {
    pub fn r#type(mut self, value: GatewayInferenceInputWebSearchToolType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn user_location(
        mut self,
        value: Patch<GatewayInferenceInputWebSearchToolUserLocation>,
    ) -> Self {
        self.user_location = value;
        self
    }
    pub fn search_context_size(
        mut self,
        value: Optional<GatewayInferenceInputWebSearchContextSize>,
    ) -> Self {
        self.search_context_size = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputWebSearchTool> {
        Ok(GatewayInferenceInputWebSearchTool {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            user_location: self.user_location,
            search_context_size: self.search_context_size,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputWebSearchTool> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputWebSearchTool::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputWebSearchToolBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputWebSearchToolBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputWebSearchTool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputWebSearchTool([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003813`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputWebSearchToolCall {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputWebSearchToolCallType,
    #[serde(rename = "status")]
    pub status: GatewayInferenceInputWebSearchToolCallStatus,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputWebSearchToolCall {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "type", "status"];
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
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("status", &self.status)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputWebSearchToolCall {
    pub fn builder() -> GatewayInferenceInputWebSearchToolCallBuilder {
        GatewayInferenceInputWebSearchToolCallBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003813";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputWebSearchToolCallBuilder {
    id: Option<String>,
    r#type: Option<GatewayInferenceInputWebSearchToolCallType>,
    status: Option<GatewayInferenceInputWebSearchToolCallStatus>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputWebSearchToolCallBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn r#type(mut self, value: GatewayInferenceInputWebSearchToolCallType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn status(mut self, value: GatewayInferenceInputWebSearchToolCallStatus) -> Self {
        self.status = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputWebSearchToolCall> {
        Ok(GatewayInferenceInputWebSearchToolCall {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputWebSearchToolCall> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputWebSearchToolCall::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputWebSearchToolCallBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputWebSearchToolCallBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputWebSearchToolCall {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputWebSearchToolCall([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003818`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputWebSearchToolCallStatus {
    InProgress,
    Searching,
    Completed,
    Failed,
    Unknown(String),
}
impl GatewayInferenceInputWebSearchToolCallStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::InProgress => "in_progress",
            Self::Searching => "searching",
            Self::Completed => "completed",
            Self::Failed => "failed",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputWebSearchToolCallStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputWebSearchToolCallStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "in_progress" => Self::InProgress,
            "searching" => Self::Searching,
            "completed" => Self::Completed,
            "failed" => Self::Failed,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputWebSearchToolCallStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputWebSearchToolCallStatus([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003817`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputWebSearchToolCallType {
    WebSearchCall,
}
impl GatewayInferenceInputWebSearchToolCallType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::WebSearchCall => "web_search_call",
        }
    }
}
impl Serialize for GatewayInferenceInputWebSearchToolCallType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputWebSearchToolCallType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "web_search_call" => Ok(Self::WebSearchCall),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputWebSearchToolCallType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputWebSearchToolCallType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003517`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputWebSearchToolType {
    WebSearchPreview,
    WebSearchPreview20250311,
    Unknown(String),
}
impl GatewayInferenceInputWebSearchToolType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::WebSearchPreview => "web_search_preview",
            Self::WebSearchPreview20250311 => "web_search_preview_2025_03_11",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceInputWebSearchToolType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputWebSearchToolType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "web_search_preview" => Self::WebSearchPreview,
            "web_search_preview_2025_03_11" => Self::WebSearchPreview20250311,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceInputWebSearchToolType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputWebSearchToolType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003522`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceInputWebSearchToolUserLocation {
    #[serde(rename = "country", default)]
    pub country: Optional<String>,
    #[serde(rename = "region", default)]
    pub region: Optional<String>,
    #[serde(rename = "city", default)]
    pub city: Optional<String>,
    #[serde(rename = "timezone", default)]
    pub timezone: Optional<String>,
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceInputWebSearchToolUserLocationType,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceInputWebSearchToolUserLocation {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["country", "region", "city", "timezone", "type"];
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
        if !self.country.is_unset() {
            map.serialize_entry("country", &self.country)?;
        }
        if !self.region.is_unset() {
            map.serialize_entry("region", &self.region)?;
        }
        if !self.city.is_unset() {
            map.serialize_entry("city", &self.city)?;
        }
        if !self.timezone.is_unset() {
            map.serialize_entry("timezone", &self.timezone)?;
        }
        map.serialize_entry("type", &self.r#type)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceInputWebSearchToolUserLocation {
    pub fn builder() -> GatewayInferenceInputWebSearchToolUserLocationBuilder {
        GatewayInferenceInputWebSearchToolUserLocationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003522";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceInputWebSearchToolUserLocationBuilder {
    country: Optional<String>,
    region: Optional<String>,
    city: Optional<String>,
    timezone: Optional<String>,
    r#type: Option<GatewayInferenceInputWebSearchToolUserLocationType>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceInputWebSearchToolUserLocationBuilder {
    pub fn country(mut self, value: Optional<String>) -> Self {
        self.country = value;
        self
    }
    pub fn region(mut self, value: Optional<String>) -> Self {
        self.region = value;
        self
    }
    pub fn city(mut self, value: Optional<String>) -> Self {
        self.city = value;
        self
    }
    pub fn timezone(mut self, value: Optional<String>) -> Self {
        self.timezone = value;
        self
    }
    pub fn r#type(mut self, value: GatewayInferenceInputWebSearchToolUserLocationType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceInputWebSearchToolUserLocation> {
        Ok(GatewayInferenceInputWebSearchToolUserLocation {
            country: self.country,
            region: self.region,
            city: self.city,
            timezone: self.timezone,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceInputWebSearchToolUserLocation> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceInputWebSearchToolUserLocation::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceInputWebSearchToolUserLocationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputWebSearchToolUserLocationBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceInputWebSearchToolUserLocation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputWebSearchToolUserLocation([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003532`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceInputWebSearchToolUserLocationType {
    Approximate,
}
impl GatewayInferenceInputWebSearchToolUserLocationType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Approximate => "approximate",
        }
    }
}
impl Serialize for GatewayInferenceInputWebSearchToolUserLocationType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceInputWebSearchToolUserLocationType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "approximate" => Ok(Self::Approximate),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceInputWebSearchToolUserLocationType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceInputWebSearchToolUserLocationType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005278`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceItemResource {
    Variant1(GatewayInferenceInputMessageResource),
    Variant2(GatewayInferenceOutputMessage),
    Variant3(GatewayInferenceFileSearchToolCall),
    Variant4(GatewayInferenceComputerToolCall),
    Variant5(GatewayInferenceComputerToolCallOutputResource),
    Variant6(GatewayInferenceWebSearchToolCall),
    Variant7(GatewayInferenceFunctionToolCallResource),
    Variant8(GatewayInferenceFunctionToolCallOutputResource),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceItemResource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceItemResource([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004244`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceKeyPress {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceKeyPressType,
    #[serde(rename = "keys")]
    pub keys: Vec<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceKeyPress {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "keys"];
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
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("keys", &self.keys)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceKeyPress {
    pub fn builder() -> GatewayInferenceKeyPressBuilder {
        GatewayInferenceKeyPressBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004244";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceKeyPressBuilder {
    r#type: Option<GatewayInferenceKeyPressType>,
    keys: Option<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceKeyPressBuilder {
    pub fn r#type(mut self, value: GatewayInferenceKeyPressType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn keys(mut self, value: Vec<String>) -> Self {
        self.keys = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceKeyPress> {
        Ok(GatewayInferenceKeyPress {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            keys: self
                .keys
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceKeyPress> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceKeyPress::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceKeyPressBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceKeyPressBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceKeyPress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceKeyPress([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004247`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceKeyPressType {
    Keypress,
}
impl GatewayInferenceKeyPressType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Keypress => "keypress",
        }
    }
}
impl Serialize for GatewayInferenceKeyPressType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceKeyPressType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "keypress" => Ok(Self::Keypress),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceKeyPressType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceKeyPressType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005802`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceListBatchesResponse {
    #[serde(rename = "data")]
    pub data: Vec<GatewayInferenceBatch>,
    #[serde(rename = "first_id", default)]
    pub first_id: Patch<String>,
    #[serde(rename = "last_id", default)]
    pub last_id: Patch<String>,
    #[serde(rename = "has_more")]
    pub has_more: bool,
    #[serde(rename = "object")]
    pub object: GatewayInferenceListBatchesResponseObject,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceListBatchesResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["data", "first_id", "last_id", "has_more", "object"];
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
        if !self.first_id.is_unset() {
            map.serialize_entry("first_id", &self.first_id)?;
        }
        if !self.last_id.is_unset() {
            map.serialize_entry("last_id", &self.last_id)?;
        }
        map.serialize_entry("has_more", &self.has_more)?;
        map.serialize_entry("object", &self.object)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceListBatchesResponse {
    pub fn builder() -> GatewayInferenceListBatchesResponseBuilder {
        GatewayInferenceListBatchesResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005802";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceListBatchesResponseBuilder {
    data: Option<Vec<GatewayInferenceBatch>>,
    first_id: Patch<String>,
    last_id: Patch<String>,
    has_more: Option<bool>,
    object: Option<GatewayInferenceListBatchesResponseObject>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceListBatchesResponseBuilder {
    pub fn data(mut self, value: Vec<GatewayInferenceBatch>) -> Self {
        self.data = Some(value);
        self
    }
    pub fn first_id(mut self, value: Patch<String>) -> Self {
        self.first_id = value;
        self
    }
    pub fn last_id(mut self, value: Patch<String>) -> Self {
        self.last_id = value;
        self
    }
    pub fn has_more(mut self, value: bool) -> Self {
        self.has_more = Some(value);
        self
    }
    pub fn object(mut self, value: GatewayInferenceListBatchesResponseObject) -> Self {
        self.object = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceListBatchesResponse> {
        Ok(GatewayInferenceListBatchesResponse {
            data: self
                .data
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            first_id: self.first_id,
            last_id: self.last_id,
            has_more: self
                .has_more
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceListBatchesResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceListBatchesResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceListBatchesResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceListBatchesResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceListBatchesResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceListBatchesResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005813`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceListBatchesResponseObject {
    List,
}
impl GatewayInferenceListBatchesResponseObject {
    pub fn as_str(&self) -> &str {
        match self {
            Self::List => "list",
        }
    }
}
impl Serialize for GatewayInferenceListBatchesResponseObject {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceListBatchesResponseObject {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "list" => Ok(Self::List),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceListBatchesResponseObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceListBatchesResponseObject([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004866`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceListFilesResponse {
    #[serde(rename = "data")]
    pub data: Vec<GatewayInferenceOpenAIFile>,
    #[serde(rename = "object")]
    pub object: GatewayInferenceListFilesResponseObject,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceListFilesResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["data", "object"];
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
        map.serialize_entry("object", &self.object)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceListFilesResponse {
    pub fn builder() -> GatewayInferenceListFilesResponseBuilder {
        GatewayInferenceListFilesResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004866";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceListFilesResponseBuilder {
    data: Option<Vec<GatewayInferenceOpenAIFile>>,
    object: Option<GatewayInferenceListFilesResponseObject>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceListFilesResponseBuilder {
    pub fn data(mut self, value: Vec<GatewayInferenceOpenAIFile>) -> Self {
        self.data = Some(value);
        self
    }
    pub fn object(mut self, value: GatewayInferenceListFilesResponseObject) -> Self {
        self.object = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceListFilesResponse> {
        Ok(GatewayInferenceListFilesResponse {
            data: self
                .data
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceListFilesResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceListFilesResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceListFilesResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceListFilesResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceListFilesResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceListFilesResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004893`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceListFilesResponseObject {
    List,
}
impl GatewayInferenceListFilesResponseObject {
    pub fn as_str(&self) -> &str {
        match self {
            Self::List => "list",
        }
    }
}
impl Serialize for GatewayInferenceListFilesResponseObject {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceListFilesResponseObject {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "list" => Ok(Self::List),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceListFilesResponseObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceListFilesResponseObject([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005132`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceListFineTuningJobCheckpointsResponse {
    #[serde(rename = "data")]
    pub data: Vec<GatewayInferenceFineTuningJobCheckpoint>,
    #[serde(rename = "object")]
    pub object: GatewayInferenceListFineTuningJobCheckpointsResponseObject,
    #[serde(rename = "first_id", default)]
    pub first_id: Patch<String>,
    #[serde(rename = "last_id", default)]
    pub last_id: Patch<String>,
    #[serde(rename = "has_more")]
    pub has_more: bool,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceListFineTuningJobCheckpointsResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["data", "object", "first_id", "last_id", "has_more"];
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
        map.serialize_entry("object", &self.object)?;
        if !self.first_id.is_unset() {
            map.serialize_entry("first_id", &self.first_id)?;
        }
        if !self.last_id.is_unset() {
            map.serialize_entry("last_id", &self.last_id)?;
        }
        map.serialize_entry("has_more", &self.has_more)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceListFineTuningJobCheckpointsResponse {
    pub fn builder() -> GatewayInferenceListFineTuningJobCheckpointsResponseBuilder {
        GatewayInferenceListFineTuningJobCheckpointsResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005132";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceListFineTuningJobCheckpointsResponseBuilder {
    data: Option<Vec<GatewayInferenceFineTuningJobCheckpoint>>,
    object: Option<GatewayInferenceListFineTuningJobCheckpointsResponseObject>,
    first_id: Patch<String>,
    last_id: Patch<String>,
    has_more: Option<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceListFineTuningJobCheckpointsResponseBuilder {
    pub fn data(mut self, value: Vec<GatewayInferenceFineTuningJobCheckpoint>) -> Self {
        self.data = Some(value);
        self
    }
    pub fn object(
        mut self,
        value: GatewayInferenceListFineTuningJobCheckpointsResponseObject,
    ) -> Self {
        self.object = Some(value);
        self
    }
    pub fn first_id(mut self, value: Patch<String>) -> Self {
        self.first_id = value;
        self
    }
    pub fn last_id(mut self, value: Patch<String>) -> Self {
        self.last_id = value;
        self
    }
    pub fn has_more(mut self, value: bool) -> Self {
        self.has_more = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceListFineTuningJobCheckpointsResponse> {
        Ok(GatewayInferenceListFineTuningJobCheckpointsResponse {
            data: self
                .data
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            first_id: self.first_id,
            last_id: self.last_id,
            has_more: self
                .has_more
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceListFineTuningJobCheckpointsResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceListFineTuningJobCheckpointsResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceListFineTuningJobCheckpointsResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceListFineTuningJobCheckpointsResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceListFineTuningJobCheckpointsResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceListFineTuningJobCheckpointsResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005161`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceListFineTuningJobCheckpointsResponseObject {
    List,
}
impl GatewayInferenceListFineTuningJobCheckpointsResponseObject {
    pub fn as_str(&self) -> &str {
        match self {
            Self::List => "list",
        }
    }
}
impl Serialize for GatewayInferenceListFineTuningJobCheckpointsResponseObject {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceListFineTuningJobCheckpointsResponseObject {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "list" => Ok(Self::List),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceListFineTuningJobCheckpointsResponseObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceListFineTuningJobCheckpointsResponseObject([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005109`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceListFineTuningJobEventsResponse {
    #[serde(rename = "data")]
    pub data: Vec<GatewayInferenceFineTuningJobEvent>,
    #[serde(rename = "object")]
    pub object: GatewayInferenceListFineTuningJobEventsResponseObject,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceListFineTuningJobEventsResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["data", "object"];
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
        map.serialize_entry("object", &self.object)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceListFineTuningJobEventsResponse {
    pub fn builder() -> GatewayInferenceListFineTuningJobEventsResponseBuilder {
        GatewayInferenceListFineTuningJobEventsResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005109";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceListFineTuningJobEventsResponseBuilder {
    data: Option<Vec<GatewayInferenceFineTuningJobEvent>>,
    object: Option<GatewayInferenceListFineTuningJobEventsResponseObject>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceListFineTuningJobEventsResponseBuilder {
    pub fn data(mut self, value: Vec<GatewayInferenceFineTuningJobEvent>) -> Self {
        self.data = Some(value);
        self
    }
    pub fn object(mut self, value: GatewayInferenceListFineTuningJobEventsResponseObject) -> Self {
        self.object = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceListFineTuningJobEventsResponse> {
        Ok(GatewayInferenceListFineTuningJobEventsResponse {
            data: self
                .data
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceListFineTuningJobEventsResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceListFineTuningJobEventsResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceListFineTuningJobEventsResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceListFineTuningJobEventsResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceListFineTuningJobEventsResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceListFineTuningJobEventsResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005124`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceListFineTuningJobEventsResponseObject {
    List,
}
impl GatewayInferenceListFineTuningJobEventsResponseObject {
    pub fn as_str(&self) -> &str {
        match self {
            Self::List => "list",
        }
    }
}
impl Serialize for GatewayInferenceListFineTuningJobEventsResponseObject {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceListFineTuningJobEventsResponseObject {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "list" => Ok(Self::List),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceListFineTuningJobEventsResponseObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceListFineTuningJobEventsResponseObject([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005189`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceListModelsResponse {
    #[serde(rename = "object")]
    pub object: GatewayInferenceListModelsResponseObject,
    #[serde(rename = "data")]
    pub data: Vec<GatewayInferenceModel>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceListModelsResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["object", "data"];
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
        map.serialize_entry("object", &self.object)?;
        map.serialize_entry("data", &self.data)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceListModelsResponse {
    pub fn builder() -> GatewayInferenceListModelsResponseBuilder {
        GatewayInferenceListModelsResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005189";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceListModelsResponseBuilder {
    object: Option<GatewayInferenceListModelsResponseObject>,
    data: Option<Vec<GatewayInferenceModel>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceListModelsResponseBuilder {
    pub fn object(mut self, value: GatewayInferenceListModelsResponseObject) -> Self {
        self.object = Some(value);
        self
    }
    pub fn data(mut self, value: Vec<GatewayInferenceModel>) -> Self {
        self.data = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceListModelsResponse> {
        Ok(GatewayInferenceListModelsResponse {
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            data: self
                .data
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceListModelsResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceListModelsResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceListModelsResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceListModelsResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceListModelsResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceListModelsResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005192`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceListModelsResponseObject {
    List,
}
impl GatewayInferenceListModelsResponseObject {
    pub fn as_str(&self) -> &str {
        match self {
            Self::List => "list",
        }
    }
}
impl Serialize for GatewayInferenceListModelsResponseObject {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceListModelsResponseObject {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "list" => Ok(Self::List),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceListModelsResponseObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceListModelsResponseObject([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005096`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceListPaginatedFineTuningJobsResponse {
    #[serde(rename = "data")]
    pub data: Vec<GatewayInferenceFineTuningJob>,
    #[serde(rename = "has_more")]
    pub has_more: bool,
    #[serde(rename = "object")]
    pub object: GatewayInferenceListPaginatedFineTuningJobsResponseObject,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceListPaginatedFineTuningJobsResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["data", "has_more", "object"];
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
        map.serialize_entry("has_more", &self.has_more)?;
        map.serialize_entry("object", &self.object)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceListPaginatedFineTuningJobsResponse {
    pub fn builder() -> GatewayInferenceListPaginatedFineTuningJobsResponseBuilder {
        GatewayInferenceListPaginatedFineTuningJobsResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005096";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceListPaginatedFineTuningJobsResponseBuilder {
    data: Option<Vec<GatewayInferenceFineTuningJob>>,
    has_more: Option<bool>,
    object: Option<GatewayInferenceListPaginatedFineTuningJobsResponseObject>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceListPaginatedFineTuningJobsResponseBuilder {
    pub fn data(mut self, value: Vec<GatewayInferenceFineTuningJob>) -> Self {
        self.data = Some(value);
        self
    }
    pub fn has_more(mut self, value: bool) -> Self {
        self.has_more = Some(value);
        self
    }
    pub fn object(
        mut self,
        value: GatewayInferenceListPaginatedFineTuningJobsResponseObject,
    ) -> Self {
        self.object = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceListPaginatedFineTuningJobsResponse> {
        Ok(GatewayInferenceListPaginatedFineTuningJobsResponse {
            data: self
                .data
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            has_more: self
                .has_more
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceListPaginatedFineTuningJobsResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceListPaginatedFineTuningJobsResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceListPaginatedFineTuningJobsResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceListPaginatedFineTuningJobsResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceListPaginatedFineTuningJobsResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceListPaginatedFineTuningJobsResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005101`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceListPaginatedFineTuningJobsResponseObject {
    List,
}
impl GatewayInferenceListPaginatedFineTuningJobsResponseObject {
    pub fn as_str(&self) -> &str {
        match self {
            Self::List => "list",
        }
    }
}
impl Serialize for GatewayInferenceListPaginatedFineTuningJobsResponseObject {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceListPaginatedFineTuningJobsResponseObject {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "list" => Ok(Self::List),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceListPaginatedFineTuningJobsResponseObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceListPaginatedFineTuningJobsResponseObject([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005503`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceListVectorStoreFilesResponse {
    #[serde(rename = "object")]
    pub object: String,
    #[serde(rename = "data")]
    pub data: Vec<GatewayInferenceVectorStoreFileObject>,
    #[serde(rename = "first_id")]
    pub first_id: Nullable<String>,
    #[serde(rename = "last_id")]
    pub last_id: Nullable<String>,
    #[serde(rename = "has_more")]
    pub has_more: bool,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceListVectorStoreFilesResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["object", "data", "first_id", "last_id", "has_more"];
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
        map.serialize_entry("object", &self.object)?;
        map.serialize_entry("data", &self.data)?;
        map.serialize_entry("first_id", &self.first_id)?;
        map.serialize_entry("last_id", &self.last_id)?;
        map.serialize_entry("has_more", &self.has_more)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceListVectorStoreFilesResponse {
    pub fn builder() -> GatewayInferenceListVectorStoreFilesResponseBuilder {
        GatewayInferenceListVectorStoreFilesResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005503";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceListVectorStoreFilesResponseBuilder {
    object: Option<String>,
    data: Option<Vec<GatewayInferenceVectorStoreFileObject>>,
    first_id: Option<Nullable<String>>,
    last_id: Option<Nullable<String>>,
    has_more: Option<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceListVectorStoreFilesResponseBuilder {
    pub fn object(mut self, value: String) -> Self {
        self.object = Some(value);
        self
    }
    pub fn data(mut self, value: Vec<GatewayInferenceVectorStoreFileObject>) -> Self {
        self.data = Some(value);
        self
    }
    pub fn first_id(mut self, value: Nullable<String>) -> Self {
        self.first_id = Some(value);
        self
    }
    pub fn last_id(mut self, value: Nullable<String>) -> Self {
        self.last_id = Some(value);
        self
    }
    pub fn has_more(mut self, value: bool) -> Self {
        self.has_more = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceListVectorStoreFilesResponse> {
        Ok(GatewayInferenceListVectorStoreFilesResponse {
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            data: self
                .data
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            first_id: self
                .first_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            last_id: self
                .last_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            has_more: self
                .has_more
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceListVectorStoreFilesResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceListVectorStoreFilesResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceListVectorStoreFilesResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceListVectorStoreFilesResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceListVectorStoreFilesResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceListVectorStoreFilesResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005390`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceListVectorStoresResponse {
    #[serde(rename = "object")]
    pub object: String,
    #[serde(rename = "data")]
    pub data: Vec<GatewayInferenceVectorStoreObject>,
    #[serde(rename = "first_id")]
    pub first_id: Nullable<String>,
    #[serde(rename = "last_id")]
    pub last_id: Nullable<String>,
    #[serde(rename = "has_more")]
    pub has_more: bool,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceListVectorStoresResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["object", "data", "first_id", "last_id", "has_more"];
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
        map.serialize_entry("object", &self.object)?;
        map.serialize_entry("data", &self.data)?;
        map.serialize_entry("first_id", &self.first_id)?;
        map.serialize_entry("last_id", &self.last_id)?;
        map.serialize_entry("has_more", &self.has_more)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceListVectorStoresResponse {
    pub fn builder() -> GatewayInferenceListVectorStoresResponseBuilder {
        GatewayInferenceListVectorStoresResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005390";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceListVectorStoresResponseBuilder {
    object: Option<String>,
    data: Option<Vec<GatewayInferenceVectorStoreObject>>,
    first_id: Option<Nullable<String>>,
    last_id: Option<Nullable<String>>,
    has_more: Option<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceListVectorStoresResponseBuilder {
    pub fn object(mut self, value: String) -> Self {
        self.object = Some(value);
        self
    }
    pub fn data(mut self, value: Vec<GatewayInferenceVectorStoreObject>) -> Self {
        self.data = Some(value);
        self
    }
    pub fn first_id(mut self, value: Nullable<String>) -> Self {
        self.first_id = Some(value);
        self
    }
    pub fn last_id(mut self, value: Nullable<String>) -> Self {
        self.last_id = Some(value);
        self
    }
    pub fn has_more(mut self, value: bool) -> Self {
        self.has_more = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceListVectorStoresResponse> {
        Ok(GatewayInferenceListVectorStoresResponse {
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            data: self
                .data
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            first_id: self
                .first_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            last_id: self
                .last_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            has_more: self
                .has_more
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceListVectorStoresResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceListVectorStoresResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceListVectorStoresResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceListVectorStoresResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceListVectorStoresResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceListVectorStoresResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005899`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceLogObject {
    #[serde(rename = "_id")]
    pub _id: Nullable<String>,
    #[serde(rename = "request")]
    pub request: GatewayInferenceLogRequest,
    #[serde(rename = "response")]
    pub response: GatewayInferenceLogResponse,
    #[serde(rename = "organisation_id")]
    pub organisation_id: Nullable<String>,
    #[serde(rename = "created_at")]
    pub created_at: Nullable<String>,
    #[serde(rename = "metrics", default)]
    pub metrics: Optional<GatewayInferenceAnalyticsMetrics>,
    #[serde(rename = "finalUntransformedRequest", default)]
    pub final_untransformed_request: Optional<GatewayInferenceRequestResponseObject>,
    #[serde(rename = "originalResponse", default)]
    pub original_response: Optional<GatewayInferenceRequestResponseObject>,
    #[serde(rename = "transformedRequest", default)]
    pub transformed_request: Optional<GatewayInferenceRequestResponseObject>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceLogObject {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "_id",
            "request",
            "response",
            "organisation_id",
            "created_at",
            "metrics",
            "finalUntransformedRequest",
            "originalResponse",
            "transformedRequest",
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
        map.serialize_entry("_id", &self._id)?;
        map.serialize_entry("request", &self.request)?;
        map.serialize_entry("response", &self.response)?;
        map.serialize_entry("organisation_id", &self.organisation_id)?;
        map.serialize_entry("created_at", &self.created_at)?;
        if !self.metrics.is_unset() {
            map.serialize_entry("metrics", &self.metrics)?;
        }
        if !self.final_untransformed_request.is_unset() {
            map.serialize_entry(
                "finalUntransformedRequest",
                &self.final_untransformed_request,
            )?;
        }
        if !self.original_response.is_unset() {
            map.serialize_entry("originalResponse", &self.original_response)?;
        }
        if !self.transformed_request.is_unset() {
            map.serialize_entry("transformedRequest", &self.transformed_request)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceLogObject {
    pub fn builder() -> GatewayInferenceLogObjectBuilder {
        GatewayInferenceLogObjectBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005899";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceLogObjectBuilder {
    _id: Option<Nullable<String>>,
    request: Option<GatewayInferenceLogRequest>,
    response: Option<GatewayInferenceLogResponse>,
    organisation_id: Option<Nullable<String>>,
    created_at: Option<Nullable<String>>,
    metrics: Optional<GatewayInferenceAnalyticsMetrics>,
    final_untransformed_request: Optional<GatewayInferenceRequestResponseObject>,
    original_response: Optional<GatewayInferenceRequestResponseObject>,
    transformed_request: Optional<GatewayInferenceRequestResponseObject>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceLogObjectBuilder {
    pub fn _id(mut self, value: Nullable<String>) -> Self {
        self._id = Some(value);
        self
    }
    pub fn request(mut self, value: GatewayInferenceLogRequest) -> Self {
        self.request = Some(value);
        self
    }
    pub fn response(mut self, value: GatewayInferenceLogResponse) -> Self {
        self.response = Some(value);
        self
    }
    pub fn organisation_id(mut self, value: Nullable<String>) -> Self {
        self.organisation_id = Some(value);
        self
    }
    pub fn created_at(mut self, value: Nullable<String>) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn metrics(mut self, value: Optional<GatewayInferenceAnalyticsMetrics>) -> Self {
        self.metrics = value;
        self
    }
    pub fn final_untransformed_request(
        mut self,
        value: Optional<GatewayInferenceRequestResponseObject>,
    ) -> Self {
        self.final_untransformed_request = value;
        self
    }
    pub fn original_response(
        mut self,
        value: Optional<GatewayInferenceRequestResponseObject>,
    ) -> Self {
        self.original_response = value;
        self
    }
    pub fn transformed_request(
        mut self,
        value: Optional<GatewayInferenceRequestResponseObject>,
    ) -> Self {
        self.transformed_request = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceLogObject> {
        Ok(GatewayInferenceLogObject {
            _id: self
                ._id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            request: self
                .request
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            response: self
                .response
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            organisation_id: self
                .organisation_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            metrics: self.metrics,
            final_untransformed_request: self.final_untransformed_request,
            original_response: self.original_response,
            transformed_request: self.transformed_request,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceLogObject> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceLogObject::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceLogObjectBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceLogObjectBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceLogObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceLogObject([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005904`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceLogRequest {
    #[serde(rename = "url")]
    pub url: String,
    #[serde(rename = "method")]
    pub method: GatewayInferenceLogRequestMethod,
    #[serde(rename = "headers", default)]
    pub headers: Optional<GatewayInferenceLogRequestHeaders>,
    #[serde(rename = "body", default)]
    pub body: Optional<GatewayInferenceLogRequestBody>,
    #[serde(rename = "portkeyHeaders")]
    pub portkey_headers: GatewayInferenceLogRequestPortkeyHeaders,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceLogRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["url", "method", "headers", "body", "portkeyHeaders"];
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
        map.serialize_entry("method", &self.method)?;
        if !self.headers.is_unset() {
            map.serialize_entry("headers", &self.headers)?;
        }
        if !self.body.is_unset() {
            map.serialize_entry("body", &self.body)?;
        }
        map.serialize_entry("portkeyHeaders", &self.portkey_headers)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceLogRequest {
    pub fn builder() -> GatewayInferenceLogRequestBuilder {
        GatewayInferenceLogRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005904";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceLogRequestBuilder {
    url: Option<String>,
    method: Option<GatewayInferenceLogRequestMethod>,
    headers: Optional<GatewayInferenceLogRequestHeaders>,
    body: Optional<GatewayInferenceLogRequestBody>,
    portkey_headers: Option<GatewayInferenceLogRequestPortkeyHeaders>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceLogRequestBuilder {
    pub fn url(mut self, value: String) -> Self {
        self.url = Some(value);
        self
    }
    pub fn method(mut self, value: GatewayInferenceLogRequestMethod) -> Self {
        self.method = Some(value);
        self
    }
    pub fn headers(mut self, value: Optional<GatewayInferenceLogRequestHeaders>) -> Self {
        self.headers = value;
        self
    }
    pub fn body(mut self, value: Optional<GatewayInferenceLogRequestBody>) -> Self {
        self.body = value;
        self
    }
    pub fn portkey_headers(mut self, value: GatewayInferenceLogRequestPortkeyHeaders) -> Self {
        self.portkey_headers = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceLogRequest> {
        Ok(GatewayInferenceLogRequest {
            url: self
                .url
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            method: self
                .method
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            headers: self.headers,
            body: self.body,
            portkey_headers: self
                .portkey_headers
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceLogRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceLogRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceLogRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceLogRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceLogRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceLogRequest([REDACTED])")
    }
}
