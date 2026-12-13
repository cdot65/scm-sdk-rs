//! Generated native models. Regenerate with tools/generate_models.py.
#![allow(clippy::large_enum_variant)]
#![allow(unused_imports)]
use super::support::*;
use super::*;
use crate::data::{FiniteNumber, JsonObject, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract for frozen schema `s005920`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceLogRequestBody {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceLogRequestBody {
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
impl GatewayInferenceLogRequestBody {
    pub fn builder() -> GatewayInferenceLogRequestBodyBuilder {
        GatewayInferenceLogRequestBodyBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005920";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceLogRequestBodyBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceLogRequestBodyBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceLogRequestBody> {
        Ok(GatewayInferenceLogRequestBody {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceLogRequestBody> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceLogRequestBody::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceLogRequestBodyBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceLogRequestBodyBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceLogRequestBody {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceLogRequestBody([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005917`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceLogRequestHeaders {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceLogRequestHeaders {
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
impl GatewayInferenceLogRequestHeaders {
    pub fn builder() -> GatewayInferenceLogRequestHeadersBuilder {
        GatewayInferenceLogRequestHeadersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005917";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceLogRequestHeadersBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceLogRequestHeadersBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceLogRequestHeaders> {
        Ok(GatewayInferenceLogRequestHeaders {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceLogRequestHeaders> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceLogRequestHeaders::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceLogRequestHeadersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceLogRequestHeadersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceLogRequestHeaders {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceLogRequestHeaders([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005908`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceLogRequestMethod {
    GET,
    POST,
    PUT,
    DELETE,
    PATCH,
    OPTIONS,
    HEAD,
    Unknown(String),
}
impl GatewayInferenceLogRequestMethod {
    pub fn as_str(&self) -> &str {
        match self {
            Self::GET => "GET",
            Self::POST => "POST",
            Self::PUT => "PUT",
            Self::DELETE => "DELETE",
            Self::PATCH => "PATCH",
            Self::OPTIONS => "OPTIONS",
            Self::HEAD => "HEAD",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceLogRequestMethod {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceLogRequestMethod {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "GET" => Self::GET,
            "POST" => Self::POST,
            "PUT" => Self::PUT,
            "DELETE" => Self::DELETE,
            "PATCH" => Self::PATCH,
            "OPTIONS" => Self::OPTIONS,
            "HEAD" => Self::HEAD,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceLogRequestMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceLogRequestMethod([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005922`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceLogRequestPortkeyHeaders {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceLogRequestPortkeyHeaders {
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
impl GatewayInferenceLogRequestPortkeyHeaders {
    pub fn builder() -> GatewayInferenceLogRequestPortkeyHeadersBuilder {
        GatewayInferenceLogRequestPortkeyHeadersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005922";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceLogRequestPortkeyHeadersBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceLogRequestPortkeyHeadersBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceLogRequestPortkeyHeaders> {
        Ok(GatewayInferenceLogRequestPortkeyHeaders {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceLogRequestPortkeyHeaders> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceLogRequestPortkeyHeaders::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceLogRequestPortkeyHeadersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceLogRequestPortkeyHeadersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceLogRequestPortkeyHeaders {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceLogRequestPortkeyHeaders([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005924`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceLogResponse {
    #[serde(rename = "status")]
    pub status: FiniteNumber,
    #[serde(rename = "headers", default)]
    pub headers: Optional<GatewayInferenceLogResponseHeaders>,
    #[serde(rename = "body", default)]
    pub body: Optional<GatewayInferenceLogResponseBody>,
    #[serde(rename = "responseTime")]
    pub response_time: FiniteNumber,
    #[serde(rename = "lastUsedOptionJsonPath")]
    pub last_used_option_json_path: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceLogResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "status",
            "headers",
            "body",
            "responseTime",
            "lastUsedOptionJsonPath",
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
        map.serialize_entry("status", &self.status)?;
        if !self.headers.is_unset() {
            map.serialize_entry("headers", &self.headers)?;
        }
        if !self.body.is_unset() {
            map.serialize_entry("body", &self.body)?;
        }
        map.serialize_entry("responseTime", &self.response_time)?;
        map.serialize_entry("lastUsedOptionJsonPath", &self.last_used_option_json_path)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceLogResponse {
    pub fn builder() -> GatewayInferenceLogResponseBuilder {
        GatewayInferenceLogResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005924";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceLogResponseBuilder {
    status: Option<FiniteNumber>,
    headers: Optional<GatewayInferenceLogResponseHeaders>,
    body: Optional<GatewayInferenceLogResponseBody>,
    response_time: Option<FiniteNumber>,
    last_used_option_json_path: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceLogResponseBuilder {
    pub fn status(mut self, value: FiniteNumber) -> Self {
        self.status = Some(value);
        self
    }
    pub fn headers(mut self, value: Optional<GatewayInferenceLogResponseHeaders>) -> Self {
        self.headers = value;
        self
    }
    pub fn body(mut self, value: Optional<GatewayInferenceLogResponseBody>) -> Self {
        self.body = value;
        self
    }
    pub fn response_time(mut self, value: FiniteNumber) -> Self {
        self.response_time = Some(value);
        self
    }
    pub fn last_used_option_json_path(mut self, value: String) -> Self {
        self.last_used_option_json_path = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceLogResponse> {
        Ok(GatewayInferenceLogResponse {
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            headers: self.headers,
            body: self.body,
            response_time: self
                .response_time
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            last_used_option_json_path: self
                .last_used_option_json_path
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceLogResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceLogResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceLogResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceLogResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceLogResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceLogResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005932`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceLogResponseBody {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceLogResponseBody {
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
impl GatewayInferenceLogResponseBody {
    pub fn builder() -> GatewayInferenceLogResponseBodyBuilder {
        GatewayInferenceLogResponseBodyBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005932";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceLogResponseBodyBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceLogResponseBodyBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceLogResponseBody> {
        Ok(GatewayInferenceLogResponseBody {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceLogResponseBody> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceLogResponseBody::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceLogResponseBodyBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceLogResponseBodyBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceLogResponseBody {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceLogResponseBody([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005929`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceLogResponseHeaders {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceLogResponseHeaders {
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
impl GatewayInferenceLogResponseHeaders {
    pub fn builder() -> GatewayInferenceLogResponseHeadersBuilder {
        GatewayInferenceLogResponseHeadersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005929";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceLogResponseHeadersBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceLogResponseHeadersBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceLogResponseHeaders> {
        Ok(GatewayInferenceLogResponseHeaders {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceLogResponseHeaders> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceLogResponseHeaders::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceLogResponseHeadersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceLogResponseHeadersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceLogResponseHeaders {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceLogResponseHeaders([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003890`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceMetadata(Nullable<GatewayInferenceMetadataValueValue>);
impl GatewayInferenceMetadata {
    pub fn new(value: Nullable<GatewayInferenceMetadataValueValue>) -> Self {
        Self(value)
    }
    pub fn as_inner(&self) -> &Nullable<GatewayInferenceMetadataValueValue> {
        &self.0
    }
    pub fn into_inner(self) -> Nullable<GatewayInferenceMetadataValueValue> {
        self.0
    }
}
impl fmt::Debug for GatewayInferenceMetadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceMetadata([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003892`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceMetadataValueValue {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceMetadataValueValue {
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
impl GatewayInferenceMetadataValueValue {
    pub fn builder() -> GatewayInferenceMetadataValueValueBuilder {
        GatewayInferenceMetadataValueValueBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003892";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceMetadataValueValueBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceMetadataValueValueBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceMetadataValueValue> {
        Ok(GatewayInferenceMetadataValueValue {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceMetadataValueValue> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceMetadataValueValue::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceMetadataValueValueBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceMetadataValueValueBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceMetadataValueValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceMetadataValueValue([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005194`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceModel {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "created")]
    pub created: FiniteNumber,
    #[serde(rename = "object")]
    pub object: GatewayInferenceModelObject,
    #[serde(rename = "owned_by")]
    pub owned_by: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "created", "object", "owned_by"];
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
        map.serialize_entry("created", &self.created)?;
        map.serialize_entry("object", &self.object)?;
        map.serialize_entry("owned_by", &self.owned_by)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceModel {
    pub fn builder() -> GatewayInferenceModelBuilder {
        GatewayInferenceModelBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005194";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceModelBuilder {
    id: Option<String>,
    created: Option<FiniteNumber>,
    object: Option<GatewayInferenceModelObject>,
    owned_by: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceModelBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn created(mut self, value: FiniteNumber) -> Self {
        self.created = Some(value);
        self
    }
    pub fn object(mut self, value: GatewayInferenceModelObject) -> Self {
        self.object = Some(value);
        self
    }
    pub fn owned_by(mut self, value: String) -> Self {
        self.owned_by = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceModel> {
        Ok(GatewayInferenceModel {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created: self
                .created
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            owned_by: self
                .owned_by
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceModel> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceModel::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceModel([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003904`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceModelIdsResponses(String);
impl GatewayInferenceModelIdsResponses {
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
impl fmt::Debug for GatewayInferenceModelIdsResponses {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceModelIdsResponses([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005199`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceModelObject {
    Model,
}
impl GatewayInferenceModelObject {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Model => "model",
        }
    }
}
impl Serialize for GatewayInferenceModelObject {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceModelObject {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "model" => Ok(Self::Model),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceModelObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceModelObject([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004250`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceMove {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceMoveType,
    #[serde(rename = "x")]
    pub x: FiniteNumber,
    #[serde(rename = "y")]
    pub y: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceMove {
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
impl GatewayInferenceMove {
    pub fn builder() -> GatewayInferenceMoveBuilder {
        GatewayInferenceMoveBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004250";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceMoveBuilder {
    r#type: Option<GatewayInferenceMoveType>,
    x: Option<FiniteNumber>,
    y: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceMoveBuilder {
    pub fn r#type(mut self, value: GatewayInferenceMoveType) -> Self {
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
    pub fn build(self) -> crate::Result<GatewayInferenceMove> {
        Ok(GatewayInferenceMove {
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
    ) -> crate::Result<GatewayInferenceMove> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceMove::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceMoveBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceMoveBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceMove {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceMove([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004253`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceMoveType {
    Move,
}
impl GatewayInferenceMoveType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Move => "move",
        }
    }
}
impl Serialize for GatewayInferenceMoveType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceMoveType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "move" => Ok(Self::Move),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceMoveType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceMoveType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004726`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceOcrPage {
    #[serde(rename = "index")]
    pub index: FiniteNumber,
    #[serde(rename = "markdown")]
    pub markdown: String,
    #[serde(rename = "images", default)]
    pub images: Optional<Vec<GatewayInferenceOcrPageImagesItem>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceOcrPage {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["index", "markdown", "images"];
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
        map.serialize_entry("index", &self.index)?;
        map.serialize_entry("markdown", &self.markdown)?;
        if !self.images.is_unset() {
            map.serialize_entry("images", &self.images)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceOcrPage {
    pub fn builder() -> GatewayInferenceOcrPageBuilder {
        GatewayInferenceOcrPageBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004726";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceOcrPageBuilder {
    index: Option<FiniteNumber>,
    markdown: Option<String>,
    images: Optional<Vec<GatewayInferenceOcrPageImagesItem>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceOcrPageBuilder {
    pub fn index(mut self, value: FiniteNumber) -> Self {
        self.index = Some(value);
        self
    }
    pub fn markdown(mut self, value: String) -> Self {
        self.markdown = Some(value);
        self
    }
    pub fn images(mut self, value: Optional<Vec<GatewayInferenceOcrPageImagesItem>>) -> Self {
        self.images = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceOcrPage> {
        Ok(GatewayInferenceOcrPage {
            index: self
                .index
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            markdown: self
                .markdown
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            images: self.images,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceOcrPage> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceOcrPage::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceOcrPageBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceOcrPageBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceOcrPage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceOcrPage([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004733`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceOcrPageImagesItem {
    #[serde(rename = "id", default)]
    pub id: Optional<String>,
    #[serde(rename = "image_base64", default)]
    pub image_base64: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceOcrPageImagesItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "image_base64"];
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
        if !self.image_base64.is_unset() {
            map.serialize_entry("image_base64", &self.image_base64)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceOcrPageImagesItem {
    pub fn builder() -> GatewayInferenceOcrPageImagesItemBuilder {
        GatewayInferenceOcrPageImagesItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004733";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceOcrPageImagesItemBuilder {
    id: Optional<String>,
    image_base64: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceOcrPageImagesItemBuilder {
    pub fn id(mut self, value: Optional<String>) -> Self {
        self.id = value;
        self
    }
    pub fn image_base64(mut self, value: Optional<String>) -> Self {
        self.image_base64 = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceOcrPageImagesItem> {
        Ok(GatewayInferenceOcrPageImagesItem {
            id: self.id,
            image_base64: self.image_base64,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceOcrPageImagesItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceOcrPageImagesItem::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceOcrPageImagesItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceOcrPageImagesItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceOcrPageImagesItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceOcrPageImagesItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004870`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceOpenAIFile {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "bytes")]
    pub bytes: FiniteNumber,
    #[serde(rename = "created_at")]
    pub created_at: FiniteNumber,
    #[serde(rename = "filename")]
    pub filename: String,
    #[serde(rename = "object")]
    pub object: GatewayInferenceOpenAIFileObject,
    #[serde(rename = "purpose")]
    pub purpose: GatewayInferenceOpenAIFilePurpose,
    #[serde(rename = "status")]
    pub status: GatewayInferenceOpenAIFileStatus,
    #[serde(rename = "status_details", default)]
    pub status_details: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceOpenAIFile {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "bytes",
            "created_at",
            "filename",
            "object",
            "purpose",
            "status",
            "status_details",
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
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("bytes", &self.bytes)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("filename", &self.filename)?;
        map.serialize_entry("object", &self.object)?;
        map.serialize_entry("purpose", &self.purpose)?;
        map.serialize_entry("status", &self.status)?;
        if !self.status_details.is_unset() {
            map.serialize_entry("status_details", &self.status_details)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceOpenAIFile {
    pub fn builder() -> GatewayInferenceOpenAIFileBuilder {
        GatewayInferenceOpenAIFileBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004870";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceOpenAIFileBuilder {
    id: Option<String>,
    bytes: Option<FiniteNumber>,
    created_at: Option<FiniteNumber>,
    filename: Option<String>,
    object: Option<GatewayInferenceOpenAIFileObject>,
    purpose: Option<GatewayInferenceOpenAIFilePurpose>,
    status: Option<GatewayInferenceOpenAIFileStatus>,
    status_details: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceOpenAIFileBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn bytes(mut self, value: FiniteNumber) -> Self {
        self.bytes = Some(value);
        self
    }
    pub fn created_at(mut self, value: FiniteNumber) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn filename(mut self, value: String) -> Self {
        self.filename = Some(value);
        self
    }
    pub fn object(mut self, value: GatewayInferenceOpenAIFileObject) -> Self {
        self.object = Some(value);
        self
    }
    pub fn purpose(mut self, value: GatewayInferenceOpenAIFilePurpose) -> Self {
        self.purpose = Some(value);
        self
    }
    pub fn status(mut self, value: GatewayInferenceOpenAIFileStatus) -> Self {
        self.status = Some(value);
        self
    }
    pub fn status_details(mut self, value: Patch<String>) -> Self {
        self.status_details = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceOpenAIFile> {
        Ok(GatewayInferenceOpenAIFile {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            bytes: self
                .bytes
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            filename: self
                .filename
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            purpose: self
                .purpose
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status_details: self.status_details,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceOpenAIFile> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceOpenAIFile::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceOpenAIFileBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceOpenAIFileBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceOpenAIFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceOpenAIFile([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004877`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceOpenAIFileObject {
    File,
}
impl GatewayInferenceOpenAIFileObject {
    pub fn as_str(&self) -> &str {
        match self {
            Self::File => "file",
        }
    }
}
impl Serialize for GatewayInferenceOpenAIFileObject {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceOpenAIFileObject {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "file" => Ok(Self::File),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceOpenAIFileObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceOpenAIFileObject([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004878`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceOpenAIFilePurpose {
    Assistants,
    AssistantsOutput,
    Batch,
    BatchOutput,
    FineTune,
    FineTuneResults,
    Vision,
    Unknown(String),
}
impl GatewayInferenceOpenAIFilePurpose {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Assistants => "assistants",
            Self::AssistantsOutput => "assistants_output",
            Self::Batch => "batch",
            Self::BatchOutput => "batch_output",
            Self::FineTune => "fine-tune",
            Self::FineTuneResults => "fine-tune-results",
            Self::Vision => "vision",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceOpenAIFilePurpose {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceOpenAIFilePurpose {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "assistants" => Self::Assistants,
            "assistants_output" => Self::AssistantsOutput,
            "batch" => Self::Batch,
            "batch_output" => Self::BatchOutput,
            "fine-tune" => Self::FineTune,
            "fine-tune-results" => Self::FineTuneResults,
            "vision" => Self::Vision,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceOpenAIFilePurpose {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceOpenAIFilePurpose([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004886`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceOpenAIFileStatus {
    Uploaded,
    Processed,
    Error,
    Unknown(String),
}
impl GatewayInferenceOpenAIFileStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Uploaded => "uploaded",
            Self::Processed => "processed",
            Self::Error => "error",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceOpenAIFileStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceOpenAIFileStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "uploaded" => Self::Uploaded,
            "processed" => Self::Processed,
            "error" => Self::Error,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceOpenAIFileStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceOpenAIFileStatus([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005543`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceOtherChunkingStrategyResponseParam {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceOtherChunkingStrategyResponseParamType,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceOtherChunkingStrategyResponseParam {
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
impl GatewayInferenceOtherChunkingStrategyResponseParam {
    pub fn builder() -> GatewayInferenceOtherChunkingStrategyResponseParamBuilder {
        GatewayInferenceOtherChunkingStrategyResponseParamBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005543";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceOtherChunkingStrategyResponseParamBuilder {
    r#type: Option<GatewayInferenceOtherChunkingStrategyResponseParamType>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceOtherChunkingStrategyResponseParamBuilder {
    pub fn r#type(mut self, value: GatewayInferenceOtherChunkingStrategyResponseParamType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceOtherChunkingStrategyResponseParam> {
        Ok(GatewayInferenceOtherChunkingStrategyResponseParam {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceOtherChunkingStrategyResponseParam> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceOtherChunkingStrategyResponseParam::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceOtherChunkingStrategyResponseParamBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceOtherChunkingStrategyResponseParamBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceOtherChunkingStrategyResponseParam {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceOtherChunkingStrategyResponseParam([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005546`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceOtherChunkingStrategyResponseParamType {
    Other,
}
impl GatewayInferenceOtherChunkingStrategyResponseParamType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Other => "other",
        }
    }
}
impl Serialize for GatewayInferenceOtherChunkingStrategyResponseParamType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceOtherChunkingStrategyResponseParamType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "other" => Ok(Self::Other),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceOtherChunkingStrategyResponseParamType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceOtherChunkingStrategyResponseParamType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004114`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceOutputContent {
    Variant1(GatewayInferenceOutputText),
    Variant2(GatewayInferenceRefusal),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceOutputContent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceOutputContent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004105`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceOutputItem {
    Variant1(GatewayInferenceOutputMessage),
    Variant2(GatewayInferenceFileSearchToolCall),
    Variant3(GatewayInferenceFunctionToolCall),
    Variant4(GatewayInferenceWebSearchToolCall),
    Variant5(GatewayInferenceComputerToolCall),
    Variant6(GatewayInferenceReasoningItem),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceOutputItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceOutputItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004107`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceOutputMessage {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceOutputMessageType,
    #[serde(rename = "role")]
    pub role: GatewayInferenceOutputMessageRole,
    #[serde(rename = "content")]
    pub content: Vec<GatewayInferenceOutputContent>,
    #[serde(rename = "status")]
    pub status: GatewayInferenceOutputMessageStatus,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceOutputMessage {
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
impl GatewayInferenceOutputMessage {
    pub fn builder() -> GatewayInferenceOutputMessageBuilder {
        GatewayInferenceOutputMessageBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004107";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceOutputMessageBuilder {
    id: Option<String>,
    r#type: Option<GatewayInferenceOutputMessageType>,
    role: Option<GatewayInferenceOutputMessageRole>,
    content: Option<Vec<GatewayInferenceOutputContent>>,
    status: Option<GatewayInferenceOutputMessageStatus>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceOutputMessageBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn r#type(mut self, value: GatewayInferenceOutputMessageType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn role(mut self, value: GatewayInferenceOutputMessageRole) -> Self {
        self.role = Some(value);
        self
    }
    pub fn content(mut self, value: Vec<GatewayInferenceOutputContent>) -> Self {
        self.content = Some(value);
        self
    }
    pub fn status(mut self, value: GatewayInferenceOutputMessageStatus) -> Self {
        self.status = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceOutputMessage> {
        Ok(GatewayInferenceOutputMessage {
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
    ) -> crate::Result<GatewayInferenceOutputMessage> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceOutputMessage::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceOutputMessageBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceOutputMessageBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceOutputMessage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceOutputMessage([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004112`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceOutputMessageRole {
    Assistant,
}
impl GatewayInferenceOutputMessageRole {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Assistant => "assistant",
        }
    }
}
impl Serialize for GatewayInferenceOutputMessageRole {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceOutputMessageRole {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "assistant" => Ok(Self::Assistant),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceOutputMessageRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceOutputMessageRole([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004149`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceOutputMessageStatus {
    InProgress,
    Completed,
    Incomplete,
    Unknown(String),
}
impl GatewayInferenceOutputMessageStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::InProgress => "in_progress",
            Self::Completed => "completed",
            Self::Incomplete => "incomplete",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceOutputMessageStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceOutputMessageStatus {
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
impl fmt::Debug for GatewayInferenceOutputMessageStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceOutputMessageStatus([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004111`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceOutputMessageType {
    Message,
}
impl GatewayInferenceOutputMessageType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Message => "message",
        }
    }
}
impl Serialize for GatewayInferenceOutputMessageType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceOutputMessageType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "message" => Ok(Self::Message),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceOutputMessageType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceOutputMessageType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004116`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceOutputText {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceOutputTextType,
    #[serde(rename = "text")]
    pub text: String,
    #[serde(rename = "annotations")]
    pub annotations: Vec<GatewayInferenceAnnotation>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceOutputText {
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
impl GatewayInferenceOutputText {
    pub fn builder() -> GatewayInferenceOutputTextBuilder {
        GatewayInferenceOutputTextBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004116";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceOutputTextBuilder {
    r#type: Option<GatewayInferenceOutputTextType>,
    text: Option<String>,
    annotations: Option<Vec<GatewayInferenceAnnotation>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceOutputTextBuilder {
    pub fn r#type(mut self, value: GatewayInferenceOutputTextType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn text(mut self, value: String) -> Self {
        self.text = Some(value);
        self
    }
    pub fn annotations(mut self, value: Vec<GatewayInferenceAnnotation>) -> Self {
        self.annotations = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceOutputText> {
        Ok(GatewayInferenceOutputText {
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
    ) -> crate::Result<GatewayInferenceOutputText> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceOutputText::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceOutputTextBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceOutputTextBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceOutputText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceOutputText([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004119`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceOutputTextType {
    OutputText,
}
impl GatewayInferenceOutputTextType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::OutputText => "output_text",
        }
    }
}
impl Serialize for GatewayInferenceOutputTextType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceOutputTextType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "output_text" => Ok(Self::OutputText),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceOutputTextType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceOutputTextType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003140`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceParallelToolCalls(bool);
impl GatewayInferenceParallelToolCalls {
    pub fn new(value: bool) -> Self {
        Self(value)
    }
    pub fn as_inner(&self) -> &bool {
        &self.0
    }
    pub fn into_inner(self) -> bool {
        self.0
    }
}
impl fmt::Debug for GatewayInferenceParallelToolCalls {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceParallelToolCalls([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002911`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferencePromptRenderResponse {
    #[serde(rename = "success")]
    pub success: bool,
    #[serde(rename = "data")]
    pub data: GatewayInferenceCreatePromptRenderResponseData,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferencePromptRenderResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["success", "data"];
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
        map.serialize_entry("success", &self.success)?;
        map.serialize_entry("data", &self.data)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferencePromptRenderResponse {
    pub fn builder() -> GatewayInferencePromptRenderResponseBuilder {
        GatewayInferencePromptRenderResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002911";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferencePromptRenderResponseBuilder {
    success: Option<bool>,
    data: Option<GatewayInferenceCreatePromptRenderResponseData>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferencePromptRenderResponseBuilder {
    pub fn success(mut self, value: bool) -> Self {
        self.success = Some(value);
        self
    }
    pub fn data(mut self, value: GatewayInferenceCreatePromptRenderResponseData) -> Self {
        self.data = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferencePromptRenderResponse> {
        Ok(GatewayInferencePromptRenderResponse {
            success: self
                .success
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
    ) -> crate::Result<GatewayInferencePromptRenderResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferencePromptRenderResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferencePromptRenderResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferencePromptRenderResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferencePromptRenderResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferencePromptRenderResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003908`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceReasoning {
    #[serde(rename = "effort", default)]
    pub effort: Patch<GatewayInferenceReasoningEffort>,
    #[serde(rename = "generate_summary", default)]
    pub generate_summary: Patch<GatewayInferenceReasoningGenerateSummary>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceReasoning {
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
impl GatewayInferenceReasoning {
    pub fn builder() -> GatewayInferenceReasoningBuilder {
        GatewayInferenceReasoningBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003908";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceReasoningBuilder {
    effort: Patch<GatewayInferenceReasoningEffort>,
    generate_summary: Patch<GatewayInferenceReasoningGenerateSummary>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceReasoningBuilder {
    pub fn effort(mut self, value: Patch<GatewayInferenceReasoningEffort>) -> Self {
        self.effort = value;
        self
    }
    pub fn generate_summary(
        mut self,
        value: Patch<GatewayInferenceReasoningGenerateSummary>,
    ) -> Self {
        self.generate_summary = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceReasoning> {
        Ok(GatewayInferenceReasoning {
            effort: self.effort,
            generate_summary: self.generate_summary,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceReasoning> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceReasoning::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceReasoningBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceReasoningBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceReasoning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceReasoning([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003912`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceReasoningEffort(Nullable<GatewayInferenceReasoningEffortValueValue>);
impl GatewayInferenceReasoningEffort {
    pub fn new(value: Nullable<GatewayInferenceReasoningEffortValueValue>) -> Self {
        Self(value)
    }
    pub fn as_inner(&self) -> &Nullable<GatewayInferenceReasoningEffortValueValue> {
        &self.0
    }
    pub fn into_inner(self) -> Nullable<GatewayInferenceReasoningEffortValueValue> {
        self.0
    }
}
impl fmt::Debug for GatewayInferenceReasoningEffort {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceReasoningEffort([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003914`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceReasoningEffortValueValue {
    Low,
    Medium,
    High,
    Unknown(String),
}
impl GatewayInferenceReasoningEffortValueValue {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceReasoningEffortValueValue {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceReasoningEffortValueValue {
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
impl fmt::Debug for GatewayInferenceReasoningEffortValueValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceReasoningEffortValueValue([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003920`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceReasoningGenerateSummary {
    Concise,
    Detailed,
    Unknown(String),
}
impl GatewayInferenceReasoningGenerateSummary {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Concise => "concise",
            Self::Detailed => "detailed",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceReasoningGenerateSummary {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceReasoningGenerateSummary {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "concise" => Self::Concise,
            "detailed" => Self::Detailed,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceReasoningGenerateSummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceReasoningGenerateSummary([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004288`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceReasoningItem {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceReasoningItemType,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "summary")]
    pub summary: Vec<GatewayInferenceReasoningItemSummaryItem>,
    #[serde(rename = "status", default)]
    pub status: Optional<GatewayInferenceReasoningItemStatus>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceReasoningItem {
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
impl GatewayInferenceReasoningItem {
    pub fn builder() -> GatewayInferenceReasoningItemBuilder {
        GatewayInferenceReasoningItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004288";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceReasoningItemBuilder {
    r#type: Option<GatewayInferenceReasoningItemType>,
    id: Option<String>,
    summary: Option<Vec<GatewayInferenceReasoningItemSummaryItem>>,
    status: Optional<GatewayInferenceReasoningItemStatus>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceReasoningItemBuilder {
    pub fn r#type(mut self, value: GatewayInferenceReasoningItemType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn summary(mut self, value: Vec<GatewayInferenceReasoningItemSummaryItem>) -> Self {
        self.summary = Some(value);
        self
    }
    pub fn status(mut self, value: Optional<GatewayInferenceReasoningItemStatus>) -> Self {
        self.status = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceReasoningItem> {
        Ok(GatewayInferenceReasoningItem {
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
    ) -> crate::Result<GatewayInferenceReasoningItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceReasoningItem::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceReasoningItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceReasoningItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceReasoningItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceReasoningItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004299`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceReasoningItemStatus {
    InProgress,
    Completed,
    Incomplete,
    Unknown(String),
}
impl GatewayInferenceReasoningItemStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::InProgress => "in_progress",
            Self::Completed => "completed",
            Self::Incomplete => "incomplete",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceReasoningItemStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceReasoningItemStatus {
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
impl fmt::Debug for GatewayInferenceReasoningItemStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceReasoningItemStatus([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004294`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceReasoningItemSummaryItem {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceReasoningItemSummaryItemType,
    #[serde(rename = "text")]
    pub text: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceReasoningItemSummaryItem {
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
impl GatewayInferenceReasoningItemSummaryItem {
    pub fn builder() -> GatewayInferenceReasoningItemSummaryItemBuilder {
        GatewayInferenceReasoningItemSummaryItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004294";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceReasoningItemSummaryItemBuilder {
    r#type: Option<GatewayInferenceReasoningItemSummaryItemType>,
    text: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceReasoningItemSummaryItemBuilder {
    pub fn r#type(mut self, value: GatewayInferenceReasoningItemSummaryItemType) -> Self {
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
    pub fn build(self) -> crate::Result<GatewayInferenceReasoningItemSummaryItem> {
        Ok(GatewayInferenceReasoningItemSummaryItem {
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
    ) -> crate::Result<GatewayInferenceReasoningItemSummaryItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceReasoningItemSummaryItem::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceReasoningItemSummaryItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceReasoningItemSummaryItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceReasoningItemSummaryItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceReasoningItemSummaryItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004296`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceReasoningItemSummaryItemType {
    SummaryText,
}
impl GatewayInferenceReasoningItemSummaryItemType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::SummaryText => "summary_text",
        }
    }
}
impl Serialize for GatewayInferenceReasoningItemSummaryItemType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceReasoningItemSummaryItemType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "summary_text" => Ok(Self::SummaryText),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceReasoningItemSummaryItemType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceReasoningItemSummaryItemType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004291`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceReasoningItemType {
    Reasoning,
}
impl GatewayInferenceReasoningItemType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Reasoning => "reasoning",
        }
    }
}
impl Serialize for GatewayInferenceReasoningItemType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceReasoningItemType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "reasoning" => Ok(Self::Reasoning),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceReasoningItemType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceReasoningItemType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004144`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceRefusal {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceRefusalType,
    #[serde(rename = "refusal")]
    pub refusal: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceRefusal {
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
impl GatewayInferenceRefusal {
    pub fn builder() -> GatewayInferenceRefusalBuilder {
        GatewayInferenceRefusalBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004144";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceRefusalBuilder {
    r#type: Option<GatewayInferenceRefusalType>,
    refusal: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceRefusalBuilder {
    pub fn r#type(mut self, value: GatewayInferenceRefusalType) -> Self {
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
    pub fn build(self) -> crate::Result<GatewayInferenceRefusal> {
        Ok(GatewayInferenceRefusal {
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
    ) -> crate::Result<GatewayInferenceRefusal> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceRefusal::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceRefusalBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceRefusalBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceRefusal([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004147`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceRefusalType {
    Refusal,
}
impl GatewayInferenceRefusalType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Refusal => "refusal",
        }
    }
}
impl Serialize for GatewayInferenceRefusalType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceRefusalType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "refusal" => Ok(Self::Refusal),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceRefusalType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceRefusalType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006053`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceRequestResponseObject {
    #[serde(rename = "body", default)]
    pub body: Optional<GatewayInferenceRequestResponseObjectBody>,
    #[serde(rename = "headers", default)]
    pub headers: Optional<GatewayInferenceRequestResponseObjectHeaders>,
    #[serde(rename = "url", default)]
    pub url: Optional<String>,
    #[serde(rename = "method", default)]
    pub method: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceRequestResponseObject {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["body", "headers", "url", "method"];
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
        if !self.body.is_unset() {
            map.serialize_entry("body", &self.body)?;
        }
        if !self.headers.is_unset() {
            map.serialize_entry("headers", &self.headers)?;
        }
        if !self.url.is_unset() {
            map.serialize_entry("url", &self.url)?;
        }
        if !self.method.is_unset() {
            map.serialize_entry("method", &self.method)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceRequestResponseObject {
    pub fn builder() -> GatewayInferenceRequestResponseObjectBuilder {
        GatewayInferenceRequestResponseObjectBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006053";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceRequestResponseObjectBuilder {
    body: Optional<GatewayInferenceRequestResponseObjectBody>,
    headers: Optional<GatewayInferenceRequestResponseObjectHeaders>,
    url: Optional<String>,
    method: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceRequestResponseObjectBuilder {
    pub fn body(mut self, value: Optional<GatewayInferenceRequestResponseObjectBody>) -> Self {
        self.body = value;
        self
    }
    pub fn headers(
        mut self,
        value: Optional<GatewayInferenceRequestResponseObjectHeaders>,
    ) -> Self {
        self.headers = value;
        self
    }
    pub fn url(mut self, value: Optional<String>) -> Self {
        self.url = value;
        self
    }
    pub fn method(mut self, value: Optional<String>) -> Self {
        self.method = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceRequestResponseObject> {
        Ok(GatewayInferenceRequestResponseObject {
            body: self.body,
            headers: self.headers,
            url: self.url,
            method: self.method,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceRequestResponseObject> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceRequestResponseObject::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceRequestResponseObjectBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceRequestResponseObjectBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceRequestResponseObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceRequestResponseObject([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006057`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceRequestResponseObjectBody {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceRequestResponseObjectBody {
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
impl GatewayInferenceRequestResponseObjectBody {
    pub fn builder() -> GatewayInferenceRequestResponseObjectBodyBuilder {
        GatewayInferenceRequestResponseObjectBodyBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006057";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceRequestResponseObjectBodyBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceRequestResponseObjectBodyBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceRequestResponseObjectBody> {
        Ok(GatewayInferenceRequestResponseObjectBody {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceRequestResponseObjectBody> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceRequestResponseObjectBody::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceRequestResponseObjectBodyBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceRequestResponseObjectBodyBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceRequestResponseObjectBody {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceRequestResponseObjectBody([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006060`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceRequestResponseObjectHeaders {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceRequestResponseObjectHeaders {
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
impl GatewayInferenceRequestResponseObjectHeaders {
    pub fn builder() -> GatewayInferenceRequestResponseObjectHeadersBuilder {
        GatewayInferenceRequestResponseObjectHeadersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006060";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceRequestResponseObjectHeadersBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceRequestResponseObjectHeadersBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceRequestResponseObjectHeaders> {
        Ok(GatewayInferenceRequestResponseObjectHeaders {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceRequestResponseObjectHeaders> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceRequestResponseObjectHeaders::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceRequestResponseObjectHeadersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceRequestResponseObjectHeadersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceRequestResponseObjectHeaders {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceRequestResponseObjectHeaders([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004681`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceRerankResult {
    #[serde(rename = "index")]
    pub index: FiniteNumber,
    #[serde(rename = "relevance_score")]
    pub relevance_score: FiniteNumber,
    #[serde(rename = "document", default)]
    pub document: Optional<GatewayInferenceRerankResultDocument>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceRerankResult {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["index", "relevance_score", "document"];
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
        map.serialize_entry("index", &self.index)?;
        map.serialize_entry("relevance_score", &self.relevance_score)?;
        if !self.document.is_unset() {
            map.serialize_entry("document", &self.document)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceRerankResult {
    pub fn builder() -> GatewayInferenceRerankResultBuilder {
        GatewayInferenceRerankResultBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004681";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceRerankResultBuilder {
    index: Option<FiniteNumber>,
    relevance_score: Option<FiniteNumber>,
    document: Optional<GatewayInferenceRerankResultDocument>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceRerankResultBuilder {
    pub fn index(mut self, value: FiniteNumber) -> Self {
        self.index = Some(value);
        self
    }
    pub fn relevance_score(mut self, value: FiniteNumber) -> Self {
        self.relevance_score = Some(value);
        self
    }
    pub fn document(mut self, value: Optional<GatewayInferenceRerankResultDocument>) -> Self {
        self.document = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceRerankResult> {
        Ok(GatewayInferenceRerankResult {
            index: self
                .index
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            relevance_score: self
                .relevance_score
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            document: self.document,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceRerankResult> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceRerankResult::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceRerankResultBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceRerankResultBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceRerankResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceRerankResult([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004687`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceRerankResultDocument {
    #[serde(rename = "text", default)]
    pub text: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceRerankResultDocument {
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
        if !self.text.is_unset() {
            map.serialize_entry("text", &self.text)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceRerankResultDocument {
    pub fn builder() -> GatewayInferenceRerankResultDocumentBuilder {
        GatewayInferenceRerankResultDocumentBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004687";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceRerankResultDocumentBuilder {
    text: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceRerankResultDocumentBuilder {
    pub fn text(mut self, value: Optional<String>) -> Self {
        self.text = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceRerankResultDocument> {
        Ok(GatewayInferenceRerankResultDocument {
            text: self.text,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceRerankResultDocument> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceRerankResultDocument::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceRerankResultDocumentBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceRerankResultDocumentBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceRerankResultDocument {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceRerankResultDocument([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004693`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceRerankUsage {
    #[serde(rename = "search_units", default)]
    pub search_units: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceRerankUsage {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["search_units"];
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
        if !self.search_units.is_unset() {
            map.serialize_entry("search_units", &self.search_units)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceRerankUsage {
    pub fn builder() -> GatewayInferenceRerankUsageBuilder {
        GatewayInferenceRerankUsageBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004693";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceRerankUsageBuilder {
    search_units: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceRerankUsageBuilder {
    pub fn search_units(mut self, value: Optional<FiniteNumber>) -> Self {
        self.search_units = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceRerankUsage> {
        Ok(GatewayInferenceRerankUsage {
            search_units: self.search_units,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceRerankUsage> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceRerankUsage::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceRerankUsageBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceRerankUsageBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceRerankUsage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceRerankUsage([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003887`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponse {
    #[serde(rename = "metadata")]
    pub metadata: Nullable<GatewayInferenceMetadata>,
    #[serde(rename = "temperature")]
    pub temperature: Nullable<FiniteNumber>,
    #[serde(rename = "top_p")]
    pub top_p: Nullable<FiniteNumber>,
    #[serde(rename = "user", default)]
    pub user: Patch<String>,
    #[serde(rename = "previous_response_id", default)]
    pub previous_response_id: Patch<String>,
    #[serde(rename = "model")]
    pub model: GatewayInferenceModelIdsResponses,
    #[serde(rename = "reasoning", default)]
    pub reasoning: Patch<GatewayInferenceReasoning>,
    #[serde(rename = "max_output_tokens", default)]
    pub max_output_tokens: Patch<FiniteNumber>,
    #[serde(rename = "instructions")]
    pub instructions: Nullable<String>,
    #[serde(rename = "text", default)]
    pub text: Optional<GatewayInferenceResponseText>,
    #[serde(rename = "tools")]
    pub tools: Vec<GatewayInferenceTool>,
    #[serde(rename = "tool_choice")]
    pub tool_choice: GatewayInferenceResponseToolChoice,
    #[serde(rename = "truncation", default)]
    pub truncation: Patch<GatewayInferenceResponseTruncation>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "object")]
    pub object: GatewayInferenceResponseObject,
    #[serde(rename = "status", default)]
    pub status: Optional<GatewayInferenceResponseStatus>,
    #[serde(rename = "created_at")]
    pub created_at: FiniteNumber,
    #[serde(rename = "error")]
    pub error: Nullable<GatewayInferenceResponseError>,
    #[serde(rename = "incomplete_details")]
    pub incomplete_details: Nullable<GatewayInferenceResponseIncompleteDetails>,
    #[serde(rename = "output")]
    pub output: Vec<GatewayInferenceOutputItem>,
    #[serde(rename = "output_text", default)]
    pub output_text: Patch<String>,
    #[serde(rename = "usage", default)]
    pub usage: Patch<GatewayInferenceResponseUsage>,
    #[serde(rename = "parallel_tool_calls")]
    pub parallel_tool_calls: bool,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "metadata",
            "temperature",
            "top_p",
            "user",
            "previous_response_id",
            "model",
            "reasoning",
            "max_output_tokens",
            "instructions",
            "text",
            "tools",
            "tool_choice",
            "truncation",
            "id",
            "object",
            "status",
            "created_at",
            "error",
            "incomplete_details",
            "output",
            "output_text",
            "usage",
            "parallel_tool_calls",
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
        map.serialize_entry("metadata", &self.metadata)?;
        map.serialize_entry("temperature", &self.temperature)?;
        map.serialize_entry("top_p", &self.top_p)?;
        if !self.user.is_unset() {
            map.serialize_entry("user", &self.user)?;
        }
        if !self.previous_response_id.is_unset() {
            map.serialize_entry("previous_response_id", &self.previous_response_id)?;
        }
        map.serialize_entry("model", &self.model)?;
        if !self.reasoning.is_unset() {
            map.serialize_entry("reasoning", &self.reasoning)?;
        }
        if !self.max_output_tokens.is_unset() {
            map.serialize_entry("max_output_tokens", &self.max_output_tokens)?;
        }
        map.serialize_entry("instructions", &self.instructions)?;
        if !self.text.is_unset() {
            map.serialize_entry("text", &self.text)?;
        }
        map.serialize_entry("tools", &self.tools)?;
        map.serialize_entry("tool_choice", &self.tool_choice)?;
        if !self.truncation.is_unset() {
            map.serialize_entry("truncation", &self.truncation)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("object", &self.object)?;
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("error", &self.error)?;
        map.serialize_entry("incomplete_details", &self.incomplete_details)?;
        map.serialize_entry("output", &self.output)?;
        if !self.output_text.is_unset() {
            map.serialize_entry("output_text", &self.output_text)?;
        }
        if !self.usage.is_unset() {
            map.serialize_entry("usage", &self.usage)?;
        }
        map.serialize_entry("parallel_tool_calls", &self.parallel_tool_calls)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceResponse {
    pub fn builder() -> GatewayInferenceResponseBuilder {
        GatewayInferenceResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003887";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseBuilder {
    metadata: Option<Nullable<GatewayInferenceMetadata>>,
    temperature: Option<Nullable<FiniteNumber>>,
    top_p: Option<Nullable<FiniteNumber>>,
    user: Patch<String>,
    previous_response_id: Patch<String>,
    model: Option<GatewayInferenceModelIdsResponses>,
    reasoning: Patch<GatewayInferenceReasoning>,
    max_output_tokens: Patch<FiniteNumber>,
    instructions: Option<Nullable<String>>,
    text: Optional<GatewayInferenceResponseText>,
    tools: Option<Vec<GatewayInferenceTool>>,
    tool_choice: Option<GatewayInferenceResponseToolChoice>,
    truncation: Patch<GatewayInferenceResponseTruncation>,
    id: Option<String>,
    object: Option<GatewayInferenceResponseObject>,
    status: Optional<GatewayInferenceResponseStatus>,
    created_at: Option<FiniteNumber>,
    error: Option<Nullable<GatewayInferenceResponseError>>,
    incomplete_details: Option<Nullable<GatewayInferenceResponseIncompleteDetails>>,
    output: Option<Vec<GatewayInferenceOutputItem>>,
    output_text: Patch<String>,
    usage: Patch<GatewayInferenceResponseUsage>,
    parallel_tool_calls: Option<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseBuilder {
    pub fn metadata(mut self, value: Nullable<GatewayInferenceMetadata>) -> Self {
        self.metadata = Some(value);
        self
    }
    pub fn temperature(mut self, value: Nullable<FiniteNumber>) -> Self {
        self.temperature = Some(value);
        self
    }
    pub fn top_p(mut self, value: Nullable<FiniteNumber>) -> Self {
        self.top_p = Some(value);
        self
    }
    pub fn user(mut self, value: Patch<String>) -> Self {
        self.user = value;
        self
    }
    pub fn previous_response_id(mut self, value: Patch<String>) -> Self {
        self.previous_response_id = value;
        self
    }
    pub fn model(mut self, value: GatewayInferenceModelIdsResponses) -> Self {
        self.model = Some(value);
        self
    }
    pub fn reasoning(mut self, value: Patch<GatewayInferenceReasoning>) -> Self {
        self.reasoning = value;
        self
    }
    pub fn max_output_tokens(mut self, value: Patch<FiniteNumber>) -> Self {
        self.max_output_tokens = value;
        self
    }
    pub fn instructions(mut self, value: Nullable<String>) -> Self {
        self.instructions = Some(value);
        self
    }
    pub fn text(mut self, value: Optional<GatewayInferenceResponseText>) -> Self {
        self.text = value;
        self
    }
    pub fn tools(mut self, value: Vec<GatewayInferenceTool>) -> Self {
        self.tools = Some(value);
        self
    }
    pub fn tool_choice(mut self, value: GatewayInferenceResponseToolChoice) -> Self {
        self.tool_choice = Some(value);
        self
    }
    pub fn truncation(mut self, value: Patch<GatewayInferenceResponseTruncation>) -> Self {
        self.truncation = value;
        self
    }
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn object(mut self, value: GatewayInferenceResponseObject) -> Self {
        self.object = Some(value);
        self
    }
    pub fn status(mut self, value: Optional<GatewayInferenceResponseStatus>) -> Self {
        self.status = value;
        self
    }
    pub fn created_at(mut self, value: FiniteNumber) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn error(mut self, value: Nullable<GatewayInferenceResponseError>) -> Self {
        self.error = Some(value);
        self
    }
    pub fn incomplete_details(
        mut self,
        value: Nullable<GatewayInferenceResponseIncompleteDetails>,
    ) -> Self {
        self.incomplete_details = Some(value);
        self
    }
    pub fn output(mut self, value: Vec<GatewayInferenceOutputItem>) -> Self {
        self.output = Some(value);
        self
    }
    pub fn output_text(mut self, value: Patch<String>) -> Self {
        self.output_text = value;
        self
    }
    pub fn usage(mut self, value: Patch<GatewayInferenceResponseUsage>) -> Self {
        self.usage = value;
        self
    }
    pub fn parallel_tool_calls(mut self, value: bool) -> Self {
        self.parallel_tool_calls = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceResponse> {
        Ok(GatewayInferenceResponse {
            metadata: self
                .metadata
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            temperature: self
                .temperature
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            top_p: self
                .top_p
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            user: self.user,
            previous_response_id: self.previous_response_id,
            model: self
                .model
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            reasoning: self.reasoning,
            max_output_tokens: self.max_output_tokens,
            instructions: self
                .instructions
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            text: self.text,
            tools: self
                .tools
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tool_choice: self
                .tool_choice
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            truncation: self.truncation,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self.status,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            error: self
                .error
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            incomplete_details: self
                .incomplete_details
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            output: self
                .output
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            output_text: self.output_text,
            usage: self.usage,
            parallel_tool_calls: self
                .parallel_tool_calls
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004323`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseAudioDeltaEvent {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceResponseAudioDeltaEventType,
    #[serde(rename = "delta")]
    pub delta: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseAudioDeltaEvent {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "delta"];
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
        map.serialize_entry("delta", &self.delta)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceResponseAudioDeltaEvent {
    pub fn builder() -> GatewayInferenceResponseAudioDeltaEventBuilder {
        GatewayInferenceResponseAudioDeltaEventBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004323";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseAudioDeltaEventBuilder {
    r#type: Option<GatewayInferenceResponseAudioDeltaEventType>,
    delta: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseAudioDeltaEventBuilder {
    pub fn r#type(mut self, value: GatewayInferenceResponseAudioDeltaEventType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn delta(mut self, value: String) -> Self {
        self.delta = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceResponseAudioDeltaEvent> {
        Ok(GatewayInferenceResponseAudioDeltaEvent {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            delta: self
                .delta
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceResponseAudioDeltaEvent> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseAudioDeltaEvent::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseAudioDeltaEventBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseAudioDeltaEventBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponseAudioDeltaEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseAudioDeltaEvent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004326`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceResponseAudioDeltaEventType {
    ResponseAudioDelta,
}
impl GatewayInferenceResponseAudioDeltaEventType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ResponseAudioDelta => "response.audio.delta",
        }
    }
}
impl Serialize for GatewayInferenceResponseAudioDeltaEventType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceResponseAudioDeltaEventType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "response.audio.delta" => Ok(Self::ResponseAudioDelta),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceResponseAudioDeltaEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseAudioDeltaEventType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004328`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseAudioDoneEvent {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceResponseAudioDoneEventType,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseAudioDoneEvent {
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
impl GatewayInferenceResponseAudioDoneEvent {
    pub fn builder() -> GatewayInferenceResponseAudioDoneEventBuilder {
        GatewayInferenceResponseAudioDoneEventBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004328";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseAudioDoneEventBuilder {
    r#type: Option<GatewayInferenceResponseAudioDoneEventType>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseAudioDoneEventBuilder {
    pub fn r#type(mut self, value: GatewayInferenceResponseAudioDoneEventType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceResponseAudioDoneEvent> {
        Ok(GatewayInferenceResponseAudioDoneEvent {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceResponseAudioDoneEvent> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseAudioDoneEvent::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseAudioDoneEventBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseAudioDoneEventBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponseAudioDoneEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseAudioDoneEvent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004331`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceResponseAudioDoneEventType {
    ResponseAudioDone,
}
impl GatewayInferenceResponseAudioDoneEventType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ResponseAudioDone => "response.audio.done",
        }
    }
}
impl Serialize for GatewayInferenceResponseAudioDoneEventType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceResponseAudioDoneEventType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "response.audio.done" => Ok(Self::ResponseAudioDone),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceResponseAudioDoneEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseAudioDoneEventType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004332`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseAudioTranscriptDeltaEvent {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceResponseAudioTranscriptDeltaEventType,
    #[serde(rename = "delta")]
    pub delta: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseAudioTranscriptDeltaEvent {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "delta"];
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
        map.serialize_entry("delta", &self.delta)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceResponseAudioTranscriptDeltaEvent {
    pub fn builder() -> GatewayInferenceResponseAudioTranscriptDeltaEventBuilder {
        GatewayInferenceResponseAudioTranscriptDeltaEventBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004332";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseAudioTranscriptDeltaEventBuilder {
    r#type: Option<GatewayInferenceResponseAudioTranscriptDeltaEventType>,
    delta: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseAudioTranscriptDeltaEventBuilder {
    pub fn r#type(mut self, value: GatewayInferenceResponseAudioTranscriptDeltaEventType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn delta(mut self, value: String) -> Self {
        self.delta = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceResponseAudioTranscriptDeltaEvent> {
        Ok(GatewayInferenceResponseAudioTranscriptDeltaEvent {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            delta: self
                .delta
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceResponseAudioTranscriptDeltaEvent> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseAudioTranscriptDeltaEvent::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseAudioTranscriptDeltaEventBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseAudioTranscriptDeltaEventBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponseAudioTranscriptDeltaEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseAudioTranscriptDeltaEvent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004335`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceResponseAudioTranscriptDeltaEventType {
    ResponseAudioTranscriptDelta,
}
impl GatewayInferenceResponseAudioTranscriptDeltaEventType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ResponseAudioTranscriptDelta => "response.audio.transcript.delta",
        }
    }
}
impl Serialize for GatewayInferenceResponseAudioTranscriptDeltaEventType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceResponseAudioTranscriptDeltaEventType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "response.audio.transcript.delta" => Ok(Self::ResponseAudioTranscriptDelta),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceResponseAudioTranscriptDeltaEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseAudioTranscriptDeltaEventType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004337`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseAudioTranscriptDoneEvent {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceResponseAudioTranscriptDoneEventType,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseAudioTranscriptDoneEvent {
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
impl GatewayInferenceResponseAudioTranscriptDoneEvent {
    pub fn builder() -> GatewayInferenceResponseAudioTranscriptDoneEventBuilder {
        GatewayInferenceResponseAudioTranscriptDoneEventBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004337";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseAudioTranscriptDoneEventBuilder {
    r#type: Option<GatewayInferenceResponseAudioTranscriptDoneEventType>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseAudioTranscriptDoneEventBuilder {
    pub fn r#type(mut self, value: GatewayInferenceResponseAudioTranscriptDoneEventType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceResponseAudioTranscriptDoneEvent> {
        Ok(GatewayInferenceResponseAudioTranscriptDoneEvent {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceResponseAudioTranscriptDoneEvent> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseAudioTranscriptDoneEvent::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseAudioTranscriptDoneEventBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseAudioTranscriptDoneEventBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponseAudioTranscriptDoneEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseAudioTranscriptDoneEvent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004340`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceResponseAudioTranscriptDoneEventType {
    ResponseAudioTranscriptDone,
}
impl GatewayInferenceResponseAudioTranscriptDoneEventType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ResponseAudioTranscriptDone => "response.audio.transcript.done",
        }
    }
}
impl Serialize for GatewayInferenceResponseAudioTranscriptDoneEventType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceResponseAudioTranscriptDoneEventType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "response.audio.transcript.done" => Ok(Self::ResponseAudioTranscriptDone),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceResponseAudioTranscriptDoneEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseAudioTranscriptDoneEventType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004341`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseCodeInterpreterCallCodeDeltaEvent {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceResponseCodeInterpreterCallCodeDeltaEventType,
    #[serde(rename = "output_index")]
    pub output_index: FiniteNumber,
    #[serde(rename = "delta")]
    pub delta: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseCodeInterpreterCallCodeDeltaEvent {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "output_index", "delta"];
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
        map.serialize_entry("output_index", &self.output_index)?;
        map.serialize_entry("delta", &self.delta)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceResponseCodeInterpreterCallCodeDeltaEvent {
    pub fn builder() -> GatewayInferenceResponseCodeInterpreterCallCodeDeltaEventBuilder {
        GatewayInferenceResponseCodeInterpreterCallCodeDeltaEventBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004341";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseCodeInterpreterCallCodeDeltaEventBuilder {
    r#type: Option<GatewayInferenceResponseCodeInterpreterCallCodeDeltaEventType>,
    output_index: Option<FiniteNumber>,
    delta: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseCodeInterpreterCallCodeDeltaEventBuilder {
    pub fn r#type(
        mut self,
        value: GatewayInferenceResponseCodeInterpreterCallCodeDeltaEventType,
    ) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn output_index(mut self, value: FiniteNumber) -> Self {
        self.output_index = Some(value);
        self
    }
    pub fn delta(mut self, value: String) -> Self {
        self.delta = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceResponseCodeInterpreterCallCodeDeltaEvent> {
        Ok(GatewayInferenceResponseCodeInterpreterCallCodeDeltaEvent {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            output_index: self
                .output_index
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            delta: self
                .delta
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceResponseCodeInterpreterCallCodeDeltaEvent> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseCodeInterpreterCallCodeDeltaEvent::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseCodeInterpreterCallCodeDeltaEventBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseCodeInterpreterCallCodeDeltaEventBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponseCodeInterpreterCallCodeDeltaEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseCodeInterpreterCallCodeDeltaEvent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004344`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceResponseCodeInterpreterCallCodeDeltaEventType {
    ResponseCodeInterpreterCallCodeDelta,
}
impl GatewayInferenceResponseCodeInterpreterCallCodeDeltaEventType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ResponseCodeInterpreterCallCodeDelta => {
                "response.code_interpreter_call.code.delta"
            }
        }
    }
}
impl Serialize for GatewayInferenceResponseCodeInterpreterCallCodeDeltaEventType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceResponseCodeInterpreterCallCodeDeltaEventType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "response.code_interpreter_call.code.delta" => {
                Ok(Self::ResponseCodeInterpreterCallCodeDelta)
            }
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceResponseCodeInterpreterCallCodeDeltaEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseCodeInterpreterCallCodeDeltaEventType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004347`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseCodeInterpreterCallCodeDoneEvent {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceResponseCodeInterpreterCallCodeDoneEventType,
    #[serde(rename = "output_index")]
    pub output_index: FiniteNumber,
    #[serde(rename = "code")]
    pub code: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseCodeInterpreterCallCodeDoneEvent {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "output_index", "code"];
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
        map.serialize_entry("output_index", &self.output_index)?;
        map.serialize_entry("code", &self.code)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceResponseCodeInterpreterCallCodeDoneEvent {
    pub fn builder() -> GatewayInferenceResponseCodeInterpreterCallCodeDoneEventBuilder {
        GatewayInferenceResponseCodeInterpreterCallCodeDoneEventBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004347";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseCodeInterpreterCallCodeDoneEventBuilder {
    r#type: Option<GatewayInferenceResponseCodeInterpreterCallCodeDoneEventType>,
    output_index: Option<FiniteNumber>,
    code: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseCodeInterpreterCallCodeDoneEventBuilder {
    pub fn r#type(
        mut self,
        value: GatewayInferenceResponseCodeInterpreterCallCodeDoneEventType,
    ) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn output_index(mut self, value: FiniteNumber) -> Self {
        self.output_index = Some(value);
        self
    }
    pub fn code(mut self, value: String) -> Self {
        self.code = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceResponseCodeInterpreterCallCodeDoneEvent> {
        Ok(GatewayInferenceResponseCodeInterpreterCallCodeDoneEvent {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            output_index: self
                .output_index
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            code: self
                .code
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceResponseCodeInterpreterCallCodeDoneEvent> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseCodeInterpreterCallCodeDoneEvent::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseCodeInterpreterCallCodeDoneEventBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseCodeInterpreterCallCodeDoneEventBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponseCodeInterpreterCallCodeDoneEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseCodeInterpreterCallCodeDoneEvent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004350`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceResponseCodeInterpreterCallCodeDoneEventType {
    ResponseCodeInterpreterCallCodeDone,
}
impl GatewayInferenceResponseCodeInterpreterCallCodeDoneEventType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ResponseCodeInterpreterCallCodeDone => "response.code_interpreter_call.code.done",
        }
    }
}
impl Serialize for GatewayInferenceResponseCodeInterpreterCallCodeDoneEventType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceResponseCodeInterpreterCallCodeDoneEventType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "response.code_interpreter_call.code.done" => {
                Ok(Self::ResponseCodeInterpreterCallCodeDone)
            }
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceResponseCodeInterpreterCallCodeDoneEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseCodeInterpreterCallCodeDoneEventType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004353`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseCodeInterpreterCallCompletedEvent {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceResponseCodeInterpreterCallCompletedEventType,
    #[serde(rename = "output_index")]
    pub output_index: FiniteNumber,
    #[serde(rename = "code_interpreter_call")]
    pub code_interpreter_call: GatewayInferenceCodeInterpreterToolCall,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseCodeInterpreterCallCompletedEvent {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "output_index", "code_interpreter_call"];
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
        map.serialize_entry("output_index", &self.output_index)?;
        map.serialize_entry("code_interpreter_call", &self.code_interpreter_call)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceResponseCodeInterpreterCallCompletedEvent {
    pub fn builder() -> GatewayInferenceResponseCodeInterpreterCallCompletedEventBuilder {
        GatewayInferenceResponseCodeInterpreterCallCompletedEventBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004353";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseCodeInterpreterCallCompletedEventBuilder {
    r#type: Option<GatewayInferenceResponseCodeInterpreterCallCompletedEventType>,
    output_index: Option<FiniteNumber>,
    code_interpreter_call: Option<GatewayInferenceCodeInterpreterToolCall>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseCodeInterpreterCallCompletedEventBuilder {
    pub fn r#type(
        mut self,
        value: GatewayInferenceResponseCodeInterpreterCallCompletedEventType,
    ) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn output_index(mut self, value: FiniteNumber) -> Self {
        self.output_index = Some(value);
        self
    }
    pub fn code_interpreter_call(mut self, value: GatewayInferenceCodeInterpreterToolCall) -> Self {
        self.code_interpreter_call = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceResponseCodeInterpreterCallCompletedEvent> {
        Ok(GatewayInferenceResponseCodeInterpreterCallCompletedEvent {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            output_index: self
                .output_index
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            code_interpreter_call: self
                .code_interpreter_call
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceResponseCodeInterpreterCallCompletedEvent> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseCodeInterpreterCallCompletedEvent::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseCodeInterpreterCallCompletedEventBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseCodeInterpreterCallCompletedEventBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponseCodeInterpreterCallCompletedEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseCodeInterpreterCallCompletedEvent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004356`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceResponseCodeInterpreterCallCompletedEventType {
    ResponseCodeInterpreterCallCompleted,
}
impl GatewayInferenceResponseCodeInterpreterCallCompletedEventType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ResponseCodeInterpreterCallCompleted => {
                "response.code_interpreter_call.completed"
            }
        }
    }
}
impl Serialize for GatewayInferenceResponseCodeInterpreterCallCompletedEventType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceResponseCodeInterpreterCallCompletedEventType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "response.code_interpreter_call.completed" => {
                Ok(Self::ResponseCodeInterpreterCallCompleted)
            }
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceResponseCodeInterpreterCallCompletedEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseCodeInterpreterCallCompletedEventType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004385`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseCodeInterpreterCallInProgressEvent {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceResponseCodeInterpreterCallInProgressEventType,
    #[serde(rename = "output_index")]
    pub output_index: FiniteNumber,
    #[serde(rename = "code_interpreter_call")]
    pub code_interpreter_call: GatewayInferenceCodeInterpreterToolCall,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseCodeInterpreterCallInProgressEvent {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "output_index", "code_interpreter_call"];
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
        map.serialize_entry("output_index", &self.output_index)?;
        map.serialize_entry("code_interpreter_call", &self.code_interpreter_call)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceResponseCodeInterpreterCallInProgressEvent {
    pub fn builder() -> GatewayInferenceResponseCodeInterpreterCallInProgressEventBuilder {
        GatewayInferenceResponseCodeInterpreterCallInProgressEventBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004385";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseCodeInterpreterCallInProgressEventBuilder {
    r#type: Option<GatewayInferenceResponseCodeInterpreterCallInProgressEventType>,
    output_index: Option<FiniteNumber>,
    code_interpreter_call: Option<GatewayInferenceCodeInterpreterToolCall>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseCodeInterpreterCallInProgressEventBuilder {
    pub fn r#type(
        mut self,
        value: GatewayInferenceResponseCodeInterpreterCallInProgressEventType,
    ) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn output_index(mut self, value: FiniteNumber) -> Self {
        self.output_index = Some(value);
        self
    }
    pub fn code_interpreter_call(mut self, value: GatewayInferenceCodeInterpreterToolCall) -> Self {
        self.code_interpreter_call = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceResponseCodeInterpreterCallInProgressEvent> {
        Ok(GatewayInferenceResponseCodeInterpreterCallInProgressEvent {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            output_index: self
                .output_index
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            code_interpreter_call: self
                .code_interpreter_call
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceResponseCodeInterpreterCallInProgressEvent> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseCodeInterpreterCallInProgressEvent::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseCodeInterpreterCallInProgressEventBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseCodeInterpreterCallInProgressEventBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponseCodeInterpreterCallInProgressEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseCodeInterpreterCallInProgressEvent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004388`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceResponseCodeInterpreterCallInProgressEventType {
    ResponseCodeInterpreterCallInProgress,
}
impl GatewayInferenceResponseCodeInterpreterCallInProgressEventType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ResponseCodeInterpreterCallInProgress => {
                "response.code_interpreter_call.in_progress"
            }
        }
    }
}
impl Serialize for GatewayInferenceResponseCodeInterpreterCallInProgressEventType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceResponseCodeInterpreterCallInProgressEventType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "response.code_interpreter_call.in_progress" => {
                Ok(Self::ResponseCodeInterpreterCallInProgress)
            }
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceResponseCodeInterpreterCallInProgressEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseCodeInterpreterCallInProgressEventType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004390`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseCodeInterpreterCallInterpretingEvent {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceResponseCodeInterpreterCallInterpretingEventType,
    #[serde(rename = "output_index")]
    pub output_index: FiniteNumber,
    #[serde(rename = "code_interpreter_call")]
    pub code_interpreter_call: GatewayInferenceCodeInterpreterToolCall,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseCodeInterpreterCallInterpretingEvent {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "output_index", "code_interpreter_call"];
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
        map.serialize_entry("output_index", &self.output_index)?;
        map.serialize_entry("code_interpreter_call", &self.code_interpreter_call)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceResponseCodeInterpreterCallInterpretingEvent {
    pub fn builder() -> GatewayInferenceResponseCodeInterpreterCallInterpretingEventBuilder {
        GatewayInferenceResponseCodeInterpreterCallInterpretingEventBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004390";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseCodeInterpreterCallInterpretingEventBuilder {
    r#type: Option<GatewayInferenceResponseCodeInterpreterCallInterpretingEventType>,
    output_index: Option<FiniteNumber>,
    code_interpreter_call: Option<GatewayInferenceCodeInterpreterToolCall>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseCodeInterpreterCallInterpretingEventBuilder {
    pub fn r#type(
        mut self,
        value: GatewayInferenceResponseCodeInterpreterCallInterpretingEventType,
    ) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn output_index(mut self, value: FiniteNumber) -> Self {
        self.output_index = Some(value);
        self
    }
    pub fn code_interpreter_call(mut self, value: GatewayInferenceCodeInterpreterToolCall) -> Self {
        self.code_interpreter_call = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceResponseCodeInterpreterCallInterpretingEvent> {
        Ok(
            GatewayInferenceResponseCodeInterpreterCallInterpretingEvent {
                r#type: self
                    .r#type
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                output_index: self
                    .output_index
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                code_interpreter_call: self
                    .code_interpreter_call
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceResponseCodeInterpreterCallInterpretingEvent> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseCodeInterpreterCallInterpretingEvent::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseCodeInterpreterCallInterpretingEventBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceResponseCodeInterpreterCallInterpretingEventBuilder([REDACTED])",
        )
    }
}
impl fmt::Debug for GatewayInferenceResponseCodeInterpreterCallInterpretingEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseCodeInterpreterCallInterpretingEvent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004393`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceResponseCodeInterpreterCallInterpretingEventType {
    ResponseCodeInterpreterCallInterpreting,
}
impl GatewayInferenceResponseCodeInterpreterCallInterpretingEventType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ResponseCodeInterpreterCallInterpreting => {
                "response.code_interpreter_call.interpreting"
            }
        }
    }
}
impl Serialize for GatewayInferenceResponseCodeInterpreterCallInterpretingEventType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceResponseCodeInterpreterCallInterpretingEventType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "response.code_interpreter_call.interpreting" => {
                Ok(Self::ResponseCodeInterpreterCallInterpreting)
            }
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceResponseCodeInterpreterCallInterpretingEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseCodeInterpreterCallInterpretingEventType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004395`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseCompletedEvent {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceResponseCompletedEventType,
    #[serde(rename = "response")]
    pub response: GatewayInferenceResponse,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseCompletedEvent {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "response"];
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
        map.serialize_entry("response", &self.response)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceResponseCompletedEvent {
    pub fn builder() -> GatewayInferenceResponseCompletedEventBuilder {
        GatewayInferenceResponseCompletedEventBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004395";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseCompletedEventBuilder {
    r#type: Option<GatewayInferenceResponseCompletedEventType>,
    response: Option<GatewayInferenceResponse>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseCompletedEventBuilder {
    pub fn r#type(mut self, value: GatewayInferenceResponseCompletedEventType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn response(mut self, value: GatewayInferenceResponse) -> Self {
        self.response = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceResponseCompletedEvent> {
        Ok(GatewayInferenceResponseCompletedEvent {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            response: self
                .response
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceResponseCompletedEvent> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseCompletedEvent::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseCompletedEventBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseCompletedEventBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponseCompletedEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseCompletedEvent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004398`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceResponseCompletedEventType {
    ResponseCompleted,
}
impl GatewayInferenceResponseCompletedEventType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ResponseCompleted => "response.completed",
        }
    }
}
impl Serialize for GatewayInferenceResponseCompletedEventType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceResponseCompletedEventType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "response.completed" => Ok(Self::ResponseCompleted),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceResponseCompletedEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseCompletedEventType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004399`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseContentPartAddedEvent {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceResponseContentPartAddedEventType,
    #[serde(rename = "item_id")]
    pub item_id: String,
    #[serde(rename = "output_index")]
    pub output_index: FiniteNumber,
    #[serde(rename = "content_index")]
    pub content_index: FiniteNumber,
    #[serde(rename = "part")]
    pub part: GatewayInferenceOutputContent,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseContentPartAddedEvent {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "item_id", "output_index", "content_index", "part"];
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
        map.serialize_entry("item_id", &self.item_id)?;
        map.serialize_entry("output_index", &self.output_index)?;
        map.serialize_entry("content_index", &self.content_index)?;
        map.serialize_entry("part", &self.part)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceResponseContentPartAddedEvent {
    pub fn builder() -> GatewayInferenceResponseContentPartAddedEventBuilder {
        GatewayInferenceResponseContentPartAddedEventBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004399";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseContentPartAddedEventBuilder {
    r#type: Option<GatewayInferenceResponseContentPartAddedEventType>,
    item_id: Option<String>,
    output_index: Option<FiniteNumber>,
    content_index: Option<FiniteNumber>,
    part: Option<GatewayInferenceOutputContent>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseContentPartAddedEventBuilder {
    pub fn r#type(mut self, value: GatewayInferenceResponseContentPartAddedEventType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn item_id(mut self, value: String) -> Self {
        self.item_id = Some(value);
        self
    }
    pub fn output_index(mut self, value: FiniteNumber) -> Self {
        self.output_index = Some(value);
        self
    }
    pub fn content_index(mut self, value: FiniteNumber) -> Self {
        self.content_index = Some(value);
        self
    }
    pub fn part(mut self, value: GatewayInferenceOutputContent) -> Self {
        self.part = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceResponseContentPartAddedEvent> {
        Ok(GatewayInferenceResponseContentPartAddedEvent {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            item_id: self
                .item_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            output_index: self
                .output_index
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            content_index: self
                .content_index
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            part: self
                .part
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceResponseContentPartAddedEvent> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseContentPartAddedEvent::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseContentPartAddedEventBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseContentPartAddedEventBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponseContentPartAddedEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseContentPartAddedEvent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004402`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceResponseContentPartAddedEventType {
    ResponseContentPartAdded,
}
impl GatewayInferenceResponseContentPartAddedEventType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ResponseContentPartAdded => "response.content_part.added",
        }
    }
}
impl Serialize for GatewayInferenceResponseContentPartAddedEventType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceResponseContentPartAddedEventType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "response.content_part.added" => Ok(Self::ResponseContentPartAdded),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceResponseContentPartAddedEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseContentPartAddedEventType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004406`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseContentPartDoneEvent {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceResponseContentPartDoneEventType,
    #[serde(rename = "item_id")]
    pub item_id: String,
    #[serde(rename = "output_index")]
    pub output_index: FiniteNumber,
    #[serde(rename = "content_index")]
    pub content_index: FiniteNumber,
    #[serde(rename = "part")]
    pub part: GatewayInferenceOutputContent,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseContentPartDoneEvent {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "item_id", "output_index", "content_index", "part"];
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
        map.serialize_entry("item_id", &self.item_id)?;
        map.serialize_entry("output_index", &self.output_index)?;
        map.serialize_entry("content_index", &self.content_index)?;
        map.serialize_entry("part", &self.part)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceResponseContentPartDoneEvent {
    pub fn builder() -> GatewayInferenceResponseContentPartDoneEventBuilder {
        GatewayInferenceResponseContentPartDoneEventBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004406";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseContentPartDoneEventBuilder {
    r#type: Option<GatewayInferenceResponseContentPartDoneEventType>,
    item_id: Option<String>,
    output_index: Option<FiniteNumber>,
    content_index: Option<FiniteNumber>,
    part: Option<GatewayInferenceOutputContent>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseContentPartDoneEventBuilder {
    pub fn r#type(mut self, value: GatewayInferenceResponseContentPartDoneEventType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn item_id(mut self, value: String) -> Self {
        self.item_id = Some(value);
        self
    }
    pub fn output_index(mut self, value: FiniteNumber) -> Self {
        self.output_index = Some(value);
        self
    }
    pub fn content_index(mut self, value: FiniteNumber) -> Self {
        self.content_index = Some(value);
        self
    }
    pub fn part(mut self, value: GatewayInferenceOutputContent) -> Self {
        self.part = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceResponseContentPartDoneEvent> {
        Ok(GatewayInferenceResponseContentPartDoneEvent {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            item_id: self
                .item_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            output_index: self
                .output_index
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            content_index: self
                .content_index
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            part: self
                .part
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceResponseContentPartDoneEvent> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseContentPartDoneEvent::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseContentPartDoneEventBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseContentPartDoneEventBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponseContentPartDoneEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseContentPartDoneEvent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004409`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceResponseContentPartDoneEventType {
    ResponseContentPartDone,
}
impl GatewayInferenceResponseContentPartDoneEventType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ResponseContentPartDone => "response.content_part.done",
        }
    }
}
impl Serialize for GatewayInferenceResponseContentPartDoneEventType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceResponseContentPartDoneEventType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "response.content_part.done" => Ok(Self::ResponseContentPartDone),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceResponseContentPartDoneEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseContentPartDoneEventType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004413`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseCreatedEvent {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceResponseCreatedEventType,
    #[serde(rename = "response")]
    pub response: GatewayInferenceResponse,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseCreatedEvent {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "response"];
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
        map.serialize_entry("response", &self.response)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceResponseCreatedEvent {
    pub fn builder() -> GatewayInferenceResponseCreatedEventBuilder {
        GatewayInferenceResponseCreatedEventBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004413";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseCreatedEventBuilder {
    r#type: Option<GatewayInferenceResponseCreatedEventType>,
    response: Option<GatewayInferenceResponse>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseCreatedEventBuilder {
    pub fn r#type(mut self, value: GatewayInferenceResponseCreatedEventType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn response(mut self, value: GatewayInferenceResponse) -> Self {
        self.response = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceResponseCreatedEvent> {
        Ok(GatewayInferenceResponseCreatedEvent {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            response: self
                .response
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceResponseCreatedEvent> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseCreatedEvent::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseCreatedEventBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseCreatedEventBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponseCreatedEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseCreatedEvent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004416`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceResponseCreatedEventType {
    ResponseCreated,
}
impl GatewayInferenceResponseCreatedEventType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ResponseCreated => "response.created",
        }
    }
}
impl Serialize for GatewayInferenceResponseCreatedEventType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceResponseCreatedEventType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "response.created" => Ok(Self::ResponseCreated),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceResponseCreatedEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseCreatedEventType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004072`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceResponseError(Nullable<GatewayInferenceResponseErrorValueValue>);
impl GatewayInferenceResponseError {
    pub fn new(value: Nullable<GatewayInferenceResponseErrorValueValue>) -> Self {
        Self(value)
    }
    pub fn as_inner(&self) -> &Nullable<GatewayInferenceResponseErrorValueValue> {
        &self.0
    }
    pub fn into_inner(self) -> Nullable<GatewayInferenceResponseErrorValueValue> {
        self.0
    }
}
impl fmt::Debug for GatewayInferenceResponseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseError([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004076`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceResponseErrorCode {
    ServerError,
    RateLimitExceeded,
    InvalidPrompt,
    VectorStoreTimeout,
    InvalidImage,
    InvalidImageFormat,
    InvalidBase64Image,
    InvalidImageUrl,
    ImageTooLarge,
    ImageTooSmall,
    ImageParseError,
    ImageContentPolicyViolation,
    InvalidImageMode,
    ImageFileTooLarge,
    UnsupportedImageMediaType,
    EmptyImageFile,
    FailedToDownloadImage,
    ImageFileNotFound,
    Unknown(String),
}
impl GatewayInferenceResponseErrorCode {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ServerError => "server_error",
            Self::RateLimitExceeded => "rate_limit_exceeded",
            Self::InvalidPrompt => "invalid_prompt",
            Self::VectorStoreTimeout => "vector_store_timeout",
            Self::InvalidImage => "invalid_image",
            Self::InvalidImageFormat => "invalid_image_format",
            Self::InvalidBase64Image => "invalid_base64_image",
            Self::InvalidImageUrl => "invalid_image_url",
            Self::ImageTooLarge => "image_too_large",
            Self::ImageTooSmall => "image_too_small",
            Self::ImageParseError => "image_parse_error",
            Self::ImageContentPolicyViolation => "image_content_policy_violation",
            Self::InvalidImageMode => "invalid_image_mode",
            Self::ImageFileTooLarge => "image_file_too_large",
            Self::UnsupportedImageMediaType => "unsupported_image_media_type",
            Self::EmptyImageFile => "empty_image_file",
            Self::FailedToDownloadImage => "failed_to_download_image",
            Self::ImageFileNotFound => "image_file_not_found",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceResponseErrorCode {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceResponseErrorCode {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "server_error" => Self::ServerError,
            "rate_limit_exceeded" => Self::RateLimitExceeded,
            "invalid_prompt" => Self::InvalidPrompt,
            "vector_store_timeout" => Self::VectorStoreTimeout,
            "invalid_image" => Self::InvalidImage,
            "invalid_image_format" => Self::InvalidImageFormat,
            "invalid_base64_image" => Self::InvalidBase64Image,
            "invalid_image_url" => Self::InvalidImageUrl,
            "image_too_large" => Self::ImageTooLarge,
            "image_too_small" => Self::ImageTooSmall,
            "image_parse_error" => Self::ImageParseError,
            "image_content_policy_violation" => Self::ImageContentPolicyViolation,
            "invalid_image_mode" => Self::InvalidImageMode,
            "image_file_too_large" => Self::ImageFileTooLarge,
            "unsupported_image_media_type" => Self::UnsupportedImageMediaType,
            "empty_image_file" => Self::EmptyImageFile,
            "failed_to_download_image" => Self::FailedToDownloadImage,
            "image_file_not_found" => Self::ImageFileNotFound,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceResponseErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseErrorCode([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004417`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseErrorEvent {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceResponseErrorEventType,
    #[serde(rename = "code")]
    pub code: Nullable<String>,
    #[serde(rename = "message")]
    pub message: String,
    #[serde(rename = "param")]
    pub param: Nullable<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseErrorEvent {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "code", "message", "param"];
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
        map.serialize_entry("code", &self.code)?;
        map.serialize_entry("message", &self.message)?;
        map.serialize_entry("param", &self.param)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceResponseErrorEvent {
    pub fn builder() -> GatewayInferenceResponseErrorEventBuilder {
        GatewayInferenceResponseErrorEventBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004417";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseErrorEventBuilder {
    r#type: Option<GatewayInferenceResponseErrorEventType>,
    code: Option<Nullable<String>>,
    message: Option<String>,
    param: Option<Nullable<String>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseErrorEventBuilder {
    pub fn r#type(mut self, value: GatewayInferenceResponseErrorEventType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn code(mut self, value: Nullable<String>) -> Self {
        self.code = Some(value);
        self
    }
    pub fn message(mut self, value: String) -> Self {
        self.message = Some(value);
        self
    }
    pub fn param(mut self, value: Nullable<String>) -> Self {
        self.param = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceResponseErrorEvent> {
        Ok(GatewayInferenceResponseErrorEvent {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            code: self
                .code
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            message: self
                .message
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            param: self
                .param
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceResponseErrorEvent> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseErrorEvent::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseErrorEventBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseErrorEventBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponseErrorEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseErrorEvent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004420`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceResponseErrorEventType {
    Error,
}
impl GatewayInferenceResponseErrorEventType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Error => "error",
        }
    }
}
impl Serialize for GatewayInferenceResponseErrorEventType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceResponseErrorEventType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "error" => Ok(Self::Error),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceResponseErrorEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseErrorEventType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004074`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseErrorValueValue {
    #[serde(rename = "code")]
    pub code: GatewayInferenceResponseErrorCode,
    #[serde(rename = "message")]
    pub message: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseErrorValueValue {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["code", "message"];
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
        map.serialize_entry("code", &self.code)?;
        map.serialize_entry("message", &self.message)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceResponseErrorValueValue {
    pub fn builder() -> GatewayInferenceResponseErrorValueValueBuilder {
        GatewayInferenceResponseErrorValueValueBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004074";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseErrorValueValueBuilder {
    code: Option<GatewayInferenceResponseErrorCode>,
    message: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseErrorValueValueBuilder {
    pub fn code(mut self, value: GatewayInferenceResponseErrorCode) -> Self {
        self.code = Some(value);
        self
    }
    pub fn message(mut self, value: String) -> Self {
        self.message = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceResponseErrorValueValue> {
        Ok(GatewayInferenceResponseErrorValueValue {
            code: self
                .code
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            message: self
                .message
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceResponseErrorValueValue> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseErrorValueValue::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseErrorValueValueBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseErrorValueValueBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponseErrorValueValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseErrorValueValue([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004462`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseFailedEvent {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceResponseFailedEventType,
    #[serde(rename = "response")]
    pub response: GatewayInferenceResponse,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseFailedEvent {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "response"];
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
        map.serialize_entry("response", &self.response)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceResponseFailedEvent {
    pub fn builder() -> GatewayInferenceResponseFailedEventBuilder {
        GatewayInferenceResponseFailedEventBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004462";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseFailedEventBuilder {
    r#type: Option<GatewayInferenceResponseFailedEventType>,
    response: Option<GatewayInferenceResponse>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseFailedEventBuilder {
    pub fn r#type(mut self, value: GatewayInferenceResponseFailedEventType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn response(mut self, value: GatewayInferenceResponse) -> Self {
        self.response = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceResponseFailedEvent> {
        Ok(GatewayInferenceResponseFailedEvent {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            response: self
                .response
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceResponseFailedEvent> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseFailedEvent::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseFailedEventBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseFailedEventBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponseFailedEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseFailedEvent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004465`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceResponseFailedEventType {
    ResponseFailed,
}
impl GatewayInferenceResponseFailedEventType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ResponseFailed => "response.failed",
        }
    }
}
impl Serialize for GatewayInferenceResponseFailedEventType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceResponseFailedEventType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "response.failed" => Ok(Self::ResponseFailed),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceResponseFailedEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseFailedEventType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004426`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseFileSearchCallCompletedEvent {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceResponseFileSearchCallCompletedEventType,
    #[serde(rename = "output_index")]
    pub output_index: FiniteNumber,
    #[serde(rename = "item_id")]
    pub item_id: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseFileSearchCallCompletedEvent {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "output_index", "item_id"];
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
        map.serialize_entry("output_index", &self.output_index)?;
        map.serialize_entry("item_id", &self.item_id)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceResponseFileSearchCallCompletedEvent {
    pub fn builder() -> GatewayInferenceResponseFileSearchCallCompletedEventBuilder {
        GatewayInferenceResponseFileSearchCallCompletedEventBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004426";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseFileSearchCallCompletedEventBuilder {
    r#type: Option<GatewayInferenceResponseFileSearchCallCompletedEventType>,
    output_index: Option<FiniteNumber>,
    item_id: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseFileSearchCallCompletedEventBuilder {
    pub fn r#type(
        mut self,
        value: GatewayInferenceResponseFileSearchCallCompletedEventType,
    ) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn output_index(mut self, value: FiniteNumber) -> Self {
        self.output_index = Some(value);
        self
    }
    pub fn item_id(mut self, value: String) -> Self {
        self.item_id = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceResponseFileSearchCallCompletedEvent> {
        Ok(GatewayInferenceResponseFileSearchCallCompletedEvent {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            output_index: self
                .output_index
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            item_id: self
                .item_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceResponseFileSearchCallCompletedEvent> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseFileSearchCallCompletedEvent::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseFileSearchCallCompletedEventBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseFileSearchCallCompletedEventBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponseFileSearchCallCompletedEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseFileSearchCallCompletedEvent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004429`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceResponseFileSearchCallCompletedEventType {
    ResponseFileSearchCallCompleted,
}
impl GatewayInferenceResponseFileSearchCallCompletedEventType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ResponseFileSearchCallCompleted => "response.file_search_call.completed",
        }
    }
}
impl Serialize for GatewayInferenceResponseFileSearchCallCompletedEventType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceResponseFileSearchCallCompletedEventType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "response.file_search_call.completed" => Ok(Self::ResponseFileSearchCallCompleted),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceResponseFileSearchCallCompletedEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseFileSearchCallCompletedEventType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004432`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseFileSearchCallInProgressEvent {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceResponseFileSearchCallInProgressEventType,
    #[serde(rename = "output_index")]
    pub output_index: FiniteNumber,
    #[serde(rename = "item_id")]
    pub item_id: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseFileSearchCallInProgressEvent {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "output_index", "item_id"];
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
        map.serialize_entry("output_index", &self.output_index)?;
        map.serialize_entry("item_id", &self.item_id)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceResponseFileSearchCallInProgressEvent {
    pub fn builder() -> GatewayInferenceResponseFileSearchCallInProgressEventBuilder {
        GatewayInferenceResponseFileSearchCallInProgressEventBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004432";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseFileSearchCallInProgressEventBuilder {
    r#type: Option<GatewayInferenceResponseFileSearchCallInProgressEventType>,
    output_index: Option<FiniteNumber>,
    item_id: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseFileSearchCallInProgressEventBuilder {
    pub fn r#type(
        mut self,
        value: GatewayInferenceResponseFileSearchCallInProgressEventType,
    ) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn output_index(mut self, value: FiniteNumber) -> Self {
        self.output_index = Some(value);
        self
    }
    pub fn item_id(mut self, value: String) -> Self {
        self.item_id = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceResponseFileSearchCallInProgressEvent> {
        Ok(GatewayInferenceResponseFileSearchCallInProgressEvent {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            output_index: self
                .output_index
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            item_id: self
                .item_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceResponseFileSearchCallInProgressEvent> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseFileSearchCallInProgressEvent::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseFileSearchCallInProgressEventBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseFileSearchCallInProgressEventBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponseFileSearchCallInProgressEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseFileSearchCallInProgressEvent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004435`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceResponseFileSearchCallInProgressEventType {
    ResponseFileSearchCallInProgress,
}
impl GatewayInferenceResponseFileSearchCallInProgressEventType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ResponseFileSearchCallInProgress => "response.file_search_call.in_progress",
        }
    }
}
impl Serialize for GatewayInferenceResponseFileSearchCallInProgressEventType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceResponseFileSearchCallInProgressEventType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "response.file_search_call.in_progress" => Ok(Self::ResponseFileSearchCallInProgress),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceResponseFileSearchCallInProgressEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseFileSearchCallInProgressEventType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004438`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseFileSearchCallSearchingEvent {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceResponseFileSearchCallSearchingEventType,
    #[serde(rename = "output_index")]
    pub output_index: FiniteNumber,
    #[serde(rename = "item_id")]
    pub item_id: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseFileSearchCallSearchingEvent {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "output_index", "item_id"];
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
        map.serialize_entry("output_index", &self.output_index)?;
        map.serialize_entry("item_id", &self.item_id)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceResponseFileSearchCallSearchingEvent {
    pub fn builder() -> GatewayInferenceResponseFileSearchCallSearchingEventBuilder {
        GatewayInferenceResponseFileSearchCallSearchingEventBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004438";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseFileSearchCallSearchingEventBuilder {
    r#type: Option<GatewayInferenceResponseFileSearchCallSearchingEventType>,
    output_index: Option<FiniteNumber>,
    item_id: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseFileSearchCallSearchingEventBuilder {
    pub fn r#type(
        mut self,
        value: GatewayInferenceResponseFileSearchCallSearchingEventType,
    ) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn output_index(mut self, value: FiniteNumber) -> Self {
        self.output_index = Some(value);
        self
    }
    pub fn item_id(mut self, value: String) -> Self {
        self.item_id = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceResponseFileSearchCallSearchingEvent> {
        Ok(GatewayInferenceResponseFileSearchCallSearchingEvent {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            output_index: self
                .output_index
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            item_id: self
                .item_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceResponseFileSearchCallSearchingEvent> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseFileSearchCallSearchingEvent::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseFileSearchCallSearchingEventBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseFileSearchCallSearchingEventBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponseFileSearchCallSearchingEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseFileSearchCallSearchingEvent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004441`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceResponseFileSearchCallSearchingEventType {
    ResponseFileSearchCallSearching,
}
impl GatewayInferenceResponseFileSearchCallSearchingEventType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ResponseFileSearchCallSearching => "response.file_search_call.searching",
        }
    }
}
impl Serialize for GatewayInferenceResponseFileSearchCallSearchingEventType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceResponseFileSearchCallSearchingEventType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "response.file_search_call.searching" => Ok(Self::ResponseFileSearchCallSearching),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceResponseFileSearchCallSearchingEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseFileSearchCallSearchingEventType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003068`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseFormatJsonObject {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceResponseFormatJsonObjectType,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseFormatJsonObject {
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
impl GatewayInferenceResponseFormatJsonObject {
    pub fn builder() -> GatewayInferenceResponseFormatJsonObjectBuilder {
        GatewayInferenceResponseFormatJsonObjectBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003068";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseFormatJsonObjectBuilder {
    r#type: Option<GatewayInferenceResponseFormatJsonObjectType>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseFormatJsonObjectBuilder {
    pub fn r#type(mut self, value: GatewayInferenceResponseFormatJsonObjectType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceResponseFormatJsonObject> {
        Ok(GatewayInferenceResponseFormatJsonObject {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceResponseFormatJsonObject> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseFormatJsonObject::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseFormatJsonObjectBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseFormatJsonObjectBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponseFormatJsonObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseFormatJsonObject([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003071`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceResponseFormatJsonObjectType {
    JsonObject,
}
impl GatewayInferenceResponseFormatJsonObjectType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::JsonObject => "json_object",
        }
    }
}
impl Serialize for GatewayInferenceResponseFormatJsonObjectType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceResponseFormatJsonObjectType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "json_object" => Ok(Self::JsonObject),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceResponseFormatJsonObjectType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseFormatJsonObjectType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003052`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseFormatJsonSchema {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceResponseFormatJsonSchemaType,
    #[serde(rename = "json_schema")]
    pub json_schema: GatewayInferenceResponseFormatJsonSchemaJsonSchema,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseFormatJsonSchema {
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
impl GatewayInferenceResponseFormatJsonSchema {
    pub fn builder() -> GatewayInferenceResponseFormatJsonSchemaBuilder {
        GatewayInferenceResponseFormatJsonSchemaBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003052";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseFormatJsonSchemaBuilder {
    r#type: Option<GatewayInferenceResponseFormatJsonSchemaType>,
    json_schema: Option<GatewayInferenceResponseFormatJsonSchemaJsonSchema>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseFormatJsonSchemaBuilder {
    pub fn r#type(mut self, value: GatewayInferenceResponseFormatJsonSchemaType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn json_schema(
        mut self,
        value: GatewayInferenceResponseFormatJsonSchemaJsonSchema,
    ) -> Self {
        self.json_schema = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceResponseFormatJsonSchema> {
        Ok(GatewayInferenceResponseFormatJsonSchema {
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
    ) -> crate::Result<GatewayInferenceResponseFormatJsonSchema> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseFormatJsonSchema::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseFormatJsonSchemaBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseFormatJsonSchemaBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponseFormatJsonSchema {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseFormatJsonSchema([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003056`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseFormatJsonSchemaJsonSchema {
    #[serde(rename = "description", default)]
    pub description: Optional<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "schema", default)]
    pub schema: Optional<GatewayInferenceResponseFormatJsonSchemaSchema>,
    #[serde(rename = "strict", default)]
    pub strict: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseFormatJsonSchemaJsonSchema {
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
impl GatewayInferenceResponseFormatJsonSchemaJsonSchema {
    pub fn builder() -> GatewayInferenceResponseFormatJsonSchemaJsonSchemaBuilder {
        GatewayInferenceResponseFormatJsonSchemaJsonSchemaBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003056";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseFormatJsonSchemaJsonSchemaBuilder {
    description: Optional<String>,
    name: Option<String>,
    schema: Optional<GatewayInferenceResponseFormatJsonSchemaSchema>,
    strict: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseFormatJsonSchemaJsonSchemaBuilder {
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
        value: Optional<GatewayInferenceResponseFormatJsonSchemaSchema>,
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
    pub fn build(self) -> crate::Result<GatewayInferenceResponseFormatJsonSchemaJsonSchema> {
        Ok(GatewayInferenceResponseFormatJsonSchemaJsonSchema {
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
    ) -> crate::Result<GatewayInferenceResponseFormatJsonSchemaJsonSchema> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseFormatJsonSchemaJsonSchema::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseFormatJsonSchemaJsonSchemaBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseFormatJsonSchemaJsonSchemaBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponseFormatJsonSchemaJsonSchema {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseFormatJsonSchemaJsonSchema([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003062`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseFormatJsonSchemaSchema {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseFormatJsonSchemaSchema {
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
impl GatewayInferenceResponseFormatJsonSchemaSchema {
    pub fn builder() -> GatewayInferenceResponseFormatJsonSchemaSchemaBuilder {
        GatewayInferenceResponseFormatJsonSchemaSchemaBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003062";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseFormatJsonSchemaSchemaBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseFormatJsonSchemaSchemaBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceResponseFormatJsonSchemaSchema> {
        Ok(GatewayInferenceResponseFormatJsonSchemaSchema {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceResponseFormatJsonSchemaSchema> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseFormatJsonSchemaSchema::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseFormatJsonSchemaSchemaBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseFormatJsonSchemaSchemaBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponseFormatJsonSchemaSchema {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseFormatJsonSchemaSchema([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003055`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceResponseFormatJsonSchemaType {
    JsonSchema,
}
impl GatewayInferenceResponseFormatJsonSchemaType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::JsonSchema => "json_schema",
        }
    }
}
impl Serialize for GatewayInferenceResponseFormatJsonSchemaType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceResponseFormatJsonSchemaType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "json_schema" => Ok(Self::JsonSchema),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceResponseFormatJsonSchemaType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseFormatJsonSchemaType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003048`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseFormatText {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceResponseFormatTextType,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseFormatText {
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
impl GatewayInferenceResponseFormatText {
    pub fn builder() -> GatewayInferenceResponseFormatTextBuilder {
        GatewayInferenceResponseFormatTextBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003048";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseFormatTextBuilder {
    r#type: Option<GatewayInferenceResponseFormatTextType>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseFormatTextBuilder {
    pub fn r#type(mut self, value: GatewayInferenceResponseFormatTextType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceResponseFormatText> {
        Ok(GatewayInferenceResponseFormatText {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceResponseFormatText> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseFormatText::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseFormatTextBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseFormatTextBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponseFormatText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseFormatText([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003051`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceResponseFormatTextType {
    Text,
}
impl GatewayInferenceResponseFormatTextType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Text => "text",
        }
    }
}
impl Serialize for GatewayInferenceResponseFormatTextType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceResponseFormatTextType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "text" => Ok(Self::Text),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceResponseFormatTextType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseFormatTextType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004444`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseFunctionCallArgumentsDeltaEvent {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceResponseFunctionCallArgumentsDeltaEventType,
    #[serde(rename = "item_id")]
    pub item_id: String,
    #[serde(rename = "output_index")]
    pub output_index: FiniteNumber,
    #[serde(rename = "delta")]
    pub delta: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseFunctionCallArgumentsDeltaEvent {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "item_id", "output_index", "delta"];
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
        map.serialize_entry("item_id", &self.item_id)?;
        map.serialize_entry("output_index", &self.output_index)?;
        map.serialize_entry("delta", &self.delta)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceResponseFunctionCallArgumentsDeltaEvent {
    pub fn builder() -> GatewayInferenceResponseFunctionCallArgumentsDeltaEventBuilder {
        GatewayInferenceResponseFunctionCallArgumentsDeltaEventBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004444";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseFunctionCallArgumentsDeltaEventBuilder {
    r#type: Option<GatewayInferenceResponseFunctionCallArgumentsDeltaEventType>,
    item_id: Option<String>,
    output_index: Option<FiniteNumber>,
    delta: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseFunctionCallArgumentsDeltaEventBuilder {
    pub fn r#type(
        mut self,
        value: GatewayInferenceResponseFunctionCallArgumentsDeltaEventType,
    ) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn item_id(mut self, value: String) -> Self {
        self.item_id = Some(value);
        self
    }
    pub fn output_index(mut self, value: FiniteNumber) -> Self {
        self.output_index = Some(value);
        self
    }
    pub fn delta(mut self, value: String) -> Self {
        self.delta = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceResponseFunctionCallArgumentsDeltaEvent> {
        Ok(GatewayInferenceResponseFunctionCallArgumentsDeltaEvent {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            item_id: self
                .item_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            output_index: self
                .output_index
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            delta: self
                .delta
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceResponseFunctionCallArgumentsDeltaEvent> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseFunctionCallArgumentsDeltaEvent::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseFunctionCallArgumentsDeltaEventBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseFunctionCallArgumentsDeltaEventBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponseFunctionCallArgumentsDeltaEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseFunctionCallArgumentsDeltaEvent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004447`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceResponseFunctionCallArgumentsDeltaEventType {
    ResponseFunctionCallArgumentsDelta,
}
impl GatewayInferenceResponseFunctionCallArgumentsDeltaEventType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ResponseFunctionCallArgumentsDelta => "response.function_call_arguments.delta",
        }
    }
}
impl Serialize for GatewayInferenceResponseFunctionCallArgumentsDeltaEventType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceResponseFunctionCallArgumentsDeltaEventType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "response.function_call_arguments.delta" => {
                Ok(Self::ResponseFunctionCallArgumentsDelta)
            }
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceResponseFunctionCallArgumentsDeltaEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseFunctionCallArgumentsDeltaEventType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004451`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseFunctionCallArgumentsDoneEvent {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceResponseFunctionCallArgumentsDoneEventType,
    #[serde(rename = "item_id")]
    pub item_id: String,
    #[serde(rename = "output_index")]
    pub output_index: FiniteNumber,
    #[serde(rename = "arguments")]
    pub arguments: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseFunctionCallArgumentsDoneEvent {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "item_id", "output_index", "arguments"];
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
        map.serialize_entry("item_id", &self.item_id)?;
        map.serialize_entry("output_index", &self.output_index)?;
        map.serialize_entry("arguments", &self.arguments)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceResponseFunctionCallArgumentsDoneEvent {
    pub fn builder() -> GatewayInferenceResponseFunctionCallArgumentsDoneEventBuilder {
        GatewayInferenceResponseFunctionCallArgumentsDoneEventBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004451";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseFunctionCallArgumentsDoneEventBuilder {
    r#type: Option<GatewayInferenceResponseFunctionCallArgumentsDoneEventType>,
    item_id: Option<String>,
    output_index: Option<FiniteNumber>,
    arguments: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseFunctionCallArgumentsDoneEventBuilder {
    pub fn r#type(
        mut self,
        value: GatewayInferenceResponseFunctionCallArgumentsDoneEventType,
    ) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn item_id(mut self, value: String) -> Self {
        self.item_id = Some(value);
        self
    }
    pub fn output_index(mut self, value: FiniteNumber) -> Self {
        self.output_index = Some(value);
        self
    }
    pub fn arguments(mut self, value: String) -> Self {
        self.arguments = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceResponseFunctionCallArgumentsDoneEvent> {
        Ok(GatewayInferenceResponseFunctionCallArgumentsDoneEvent {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            item_id: self
                .item_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            output_index: self
                .output_index
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            arguments: self
                .arguments
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceResponseFunctionCallArgumentsDoneEvent> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseFunctionCallArgumentsDoneEvent::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseFunctionCallArgumentsDoneEventBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseFunctionCallArgumentsDoneEventBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponseFunctionCallArgumentsDoneEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseFunctionCallArgumentsDoneEvent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004454`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceResponseFunctionCallArgumentsDoneEventType {
    ResponseFunctionCallArgumentsDone,
}
impl GatewayInferenceResponseFunctionCallArgumentsDoneEventType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ResponseFunctionCallArgumentsDone => "response.function_call_arguments.done",
        }
    }
}
impl Serialize for GatewayInferenceResponseFunctionCallArgumentsDoneEventType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceResponseFunctionCallArgumentsDoneEventType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "response.function_call_arguments.done" => Ok(Self::ResponseFunctionCallArgumentsDone),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceResponseFunctionCallArgumentsDoneEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseFunctionCallArgumentsDoneEventType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004458`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseInProgressEvent {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceResponseInProgressEventType,
    #[serde(rename = "response")]
    pub response: GatewayInferenceResponse,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseInProgressEvent {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "response"];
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
        map.serialize_entry("response", &self.response)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceResponseInProgressEvent {
    pub fn builder() -> GatewayInferenceResponseInProgressEventBuilder {
        GatewayInferenceResponseInProgressEventBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004458";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseInProgressEventBuilder {
    r#type: Option<GatewayInferenceResponseInProgressEventType>,
    response: Option<GatewayInferenceResponse>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseInProgressEventBuilder {
    pub fn r#type(mut self, value: GatewayInferenceResponseInProgressEventType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn response(mut self, value: GatewayInferenceResponse) -> Self {
        self.response = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceResponseInProgressEvent> {
        Ok(GatewayInferenceResponseInProgressEvent {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            response: self
                .response
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceResponseInProgressEvent> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseInProgressEvent::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseInProgressEventBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseInProgressEventBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponseInProgressEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseInProgressEvent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004461`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceResponseInProgressEventType {
    ResponseInProgress,
}
impl GatewayInferenceResponseInProgressEventType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ResponseInProgress => "response.in_progress",
        }
    }
}
impl Serialize for GatewayInferenceResponseInProgressEventType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceResponseInProgressEventType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "response.in_progress" => Ok(Self::ResponseInProgress),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceResponseInProgressEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseInProgressEventType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004098`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseIncompleteDetails {
    #[serde(rename = "reason", default)]
    pub reason: Optional<GatewayInferenceResponseIncompleteDetailsReason>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseIncompleteDetails {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["reason"];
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
        if !self.reason.is_unset() {
            map.serialize_entry("reason", &self.reason)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceResponseIncompleteDetails {
    pub fn builder() -> GatewayInferenceResponseIncompleteDetailsBuilder {
        GatewayInferenceResponseIncompleteDetailsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004098";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseIncompleteDetailsBuilder {
    reason: Optional<GatewayInferenceResponseIncompleteDetailsReason>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseIncompleteDetailsBuilder {
    pub fn reason(
        mut self,
        value: Optional<GatewayInferenceResponseIncompleteDetailsReason>,
    ) -> Self {
        self.reason = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceResponseIncompleteDetails> {
        Ok(GatewayInferenceResponseIncompleteDetails {
            reason: self.reason,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceResponseIncompleteDetails> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseIncompleteDetails::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseIncompleteDetailsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseIncompleteDetailsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponseIncompleteDetails {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseIncompleteDetails([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004101`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceResponseIncompleteDetailsReason {
    MaxOutputTokens,
    ContentFilter,
    Unknown(String),
}
impl GatewayInferenceResponseIncompleteDetailsReason {
    pub fn as_str(&self) -> &str {
        match self {
            Self::MaxOutputTokens => "max_output_tokens",
            Self::ContentFilter => "content_filter",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceResponseIncompleteDetailsReason {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceResponseIncompleteDetailsReason {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "max_output_tokens" => Self::MaxOutputTokens,
            "content_filter" => Self::ContentFilter,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceResponseIncompleteDetailsReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseIncompleteDetailsReason([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004466`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseIncompleteEvent {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceResponseIncompleteEventType,
    #[serde(rename = "response")]
    pub response: GatewayInferenceResponse,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseIncompleteEvent {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "response"];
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
        map.serialize_entry("response", &self.response)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceResponseIncompleteEvent {
    pub fn builder() -> GatewayInferenceResponseIncompleteEventBuilder {
        GatewayInferenceResponseIncompleteEventBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004466";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseIncompleteEventBuilder {
    r#type: Option<GatewayInferenceResponseIncompleteEventType>,
    response: Option<GatewayInferenceResponse>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseIncompleteEventBuilder {
    pub fn r#type(mut self, value: GatewayInferenceResponseIncompleteEventType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn response(mut self, value: GatewayInferenceResponse) -> Self {
        self.response = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceResponseIncompleteEvent> {
        Ok(GatewayInferenceResponseIncompleteEvent {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            response: self
                .response
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceResponseIncompleteEvent> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseIncompleteEvent::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseIncompleteEventBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseIncompleteEventBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponseIncompleteEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseIncompleteEvent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004469`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceResponseIncompleteEventType {
    ResponseIncomplete,
}
impl GatewayInferenceResponseIncompleteEventType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ResponseIncomplete => "response.incomplete",
        }
    }
}
impl Serialize for GatewayInferenceResponseIncompleteEventType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceResponseIncompleteEventType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "response.incomplete" => Ok(Self::ResponseIncomplete),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceResponseIncompleteEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseIncompleteEventType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005273`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseItemList {
    #[serde(rename = "object")]
    pub object: GatewayInferenceResponseItemListObject,
    #[serde(rename = "data")]
    pub data: Vec<GatewayInferenceItemResource>,
    #[serde(rename = "has_more")]
    pub has_more: bool,
    #[serde(rename = "first_id")]
    pub first_id: String,
    #[serde(rename = "last_id")]
    pub last_id: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseItemList {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["object", "data", "has_more", "first_id", "last_id"];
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
        map.serialize_entry("has_more", &self.has_more)?;
        map.serialize_entry("first_id", &self.first_id)?;
        map.serialize_entry("last_id", &self.last_id)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceResponseItemList {
    pub fn builder() -> GatewayInferenceResponseItemListBuilder {
        GatewayInferenceResponseItemListBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005273";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseItemListBuilder {
    object: Option<GatewayInferenceResponseItemListObject>,
    data: Option<Vec<GatewayInferenceItemResource>>,
    has_more: Option<bool>,
    first_id: Option<String>,
    last_id: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseItemListBuilder {
    pub fn object(mut self, value: GatewayInferenceResponseItemListObject) -> Self {
        self.object = Some(value);
        self
    }
    pub fn data(mut self, value: Vec<GatewayInferenceItemResource>) -> Self {
        self.data = Some(value);
        self
    }
    pub fn has_more(mut self, value: bool) -> Self {
        self.has_more = Some(value);
        self
    }
    pub fn first_id(mut self, value: String) -> Self {
        self.first_id = Some(value);
        self
    }
    pub fn last_id(mut self, value: String) -> Self {
        self.last_id = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceResponseItemList> {
        Ok(GatewayInferenceResponseItemList {
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            data: self
                .data
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            has_more: self
                .has_more
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            first_id: self
                .first_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            last_id: self
                .last_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceResponseItemList> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseItemList::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseItemListBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseItemListBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponseItemList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseItemList([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005276`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceResponseItemListObject {
    List,
}
impl GatewayInferenceResponseItemListObject {
    pub fn as_str(&self) -> &str {
        match self {
            Self::List => "list",
        }
    }
}
impl Serialize for GatewayInferenceResponseItemListObject {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceResponseItemListObject {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "list" => Ok(Self::List),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceResponseItemListObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseItemListObject([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004064`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceResponseObject {
    Response,
}
impl GatewayInferenceResponseObject {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Response => "response",
        }
    }
}
impl Serialize for GatewayInferenceResponseObject {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceResponseObject {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "response" => Ok(Self::Response),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceResponseObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseObject([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004470`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseOutputItemAddedEvent {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceResponseOutputItemAddedEventType,
    #[serde(rename = "output_index")]
    pub output_index: FiniteNumber,
    #[serde(rename = "item")]
    pub item: GatewayInferenceOutputItem,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseOutputItemAddedEvent {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "output_index", "item"];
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
        map.serialize_entry("output_index", &self.output_index)?;
        map.serialize_entry("item", &self.item)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceResponseOutputItemAddedEvent {
    pub fn builder() -> GatewayInferenceResponseOutputItemAddedEventBuilder {
        GatewayInferenceResponseOutputItemAddedEventBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004470";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseOutputItemAddedEventBuilder {
    r#type: Option<GatewayInferenceResponseOutputItemAddedEventType>,
    output_index: Option<FiniteNumber>,
    item: Option<GatewayInferenceOutputItem>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseOutputItemAddedEventBuilder {
    pub fn r#type(mut self, value: GatewayInferenceResponseOutputItemAddedEventType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn output_index(mut self, value: FiniteNumber) -> Self {
        self.output_index = Some(value);
        self
    }
    pub fn item(mut self, value: GatewayInferenceOutputItem) -> Self {
        self.item = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceResponseOutputItemAddedEvent> {
        Ok(GatewayInferenceResponseOutputItemAddedEvent {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            output_index: self
                .output_index
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            item: self
                .item
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceResponseOutputItemAddedEvent> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseOutputItemAddedEvent::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseOutputItemAddedEventBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseOutputItemAddedEventBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponseOutputItemAddedEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseOutputItemAddedEvent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004473`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceResponseOutputItemAddedEventType {
    ResponseOutputItemAdded,
}
impl GatewayInferenceResponseOutputItemAddedEventType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ResponseOutputItemAdded => "response.output_item.added",
        }
    }
}
impl Serialize for GatewayInferenceResponseOutputItemAddedEventType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceResponseOutputItemAddedEventType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "response.output_item.added" => Ok(Self::ResponseOutputItemAdded),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceResponseOutputItemAddedEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseOutputItemAddedEventType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004475`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseOutputItemDoneEvent {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceResponseOutputItemDoneEventType,
    #[serde(rename = "output_index")]
    pub output_index: FiniteNumber,
    #[serde(rename = "item")]
    pub item: GatewayInferenceOutputItem,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseOutputItemDoneEvent {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "output_index", "item"];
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
        map.serialize_entry("output_index", &self.output_index)?;
        map.serialize_entry("item", &self.item)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceResponseOutputItemDoneEvent {
    pub fn builder() -> GatewayInferenceResponseOutputItemDoneEventBuilder {
        GatewayInferenceResponseOutputItemDoneEventBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004475";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseOutputItemDoneEventBuilder {
    r#type: Option<GatewayInferenceResponseOutputItemDoneEventType>,
    output_index: Option<FiniteNumber>,
    item: Option<GatewayInferenceOutputItem>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseOutputItemDoneEventBuilder {
    pub fn r#type(mut self, value: GatewayInferenceResponseOutputItemDoneEventType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn output_index(mut self, value: FiniteNumber) -> Self {
        self.output_index = Some(value);
        self
    }
    pub fn item(mut self, value: GatewayInferenceOutputItem) -> Self {
        self.item = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceResponseOutputItemDoneEvent> {
        Ok(GatewayInferenceResponseOutputItemDoneEvent {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            output_index: self
                .output_index
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            item: self
                .item
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceResponseOutputItemDoneEvent> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseOutputItemDoneEvent::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseOutputItemDoneEventBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseOutputItemDoneEventBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponseOutputItemDoneEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseOutputItemDoneEvent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004478`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceResponseOutputItemDoneEventType {
    ResponseOutputItemDone,
}
impl GatewayInferenceResponseOutputItemDoneEventType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ResponseOutputItemDone => "response.output_item.done",
        }
    }
}
impl Serialize for GatewayInferenceResponseOutputItemDoneEventType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceResponseOutputItemDoneEventType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "response.output_item.done" => Ok(Self::ResponseOutputItemDone),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceResponseOutputItemDoneEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseOutputItemDoneEventType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004480`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseRefusalDeltaEvent {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceResponseRefusalDeltaEventType,
    #[serde(rename = "item_id")]
    pub item_id: String,
    #[serde(rename = "output_index")]
    pub output_index: FiniteNumber,
    #[serde(rename = "content_index")]
    pub content_index: FiniteNumber,
    #[serde(rename = "delta")]
    pub delta: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseRefusalDeltaEvent {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "item_id", "output_index", "content_index", "delta"];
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
        map.serialize_entry("item_id", &self.item_id)?;
        map.serialize_entry("output_index", &self.output_index)?;
        map.serialize_entry("content_index", &self.content_index)?;
        map.serialize_entry("delta", &self.delta)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceResponseRefusalDeltaEvent {
    pub fn builder() -> GatewayInferenceResponseRefusalDeltaEventBuilder {
        GatewayInferenceResponseRefusalDeltaEventBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004480";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseRefusalDeltaEventBuilder {
    r#type: Option<GatewayInferenceResponseRefusalDeltaEventType>,
    item_id: Option<String>,
    output_index: Option<FiniteNumber>,
    content_index: Option<FiniteNumber>,
    delta: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseRefusalDeltaEventBuilder {
    pub fn r#type(mut self, value: GatewayInferenceResponseRefusalDeltaEventType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn item_id(mut self, value: String) -> Self {
        self.item_id = Some(value);
        self
    }
    pub fn output_index(mut self, value: FiniteNumber) -> Self {
        self.output_index = Some(value);
        self
    }
    pub fn content_index(mut self, value: FiniteNumber) -> Self {
        self.content_index = Some(value);
        self
    }
    pub fn delta(mut self, value: String) -> Self {
        self.delta = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceResponseRefusalDeltaEvent> {
        Ok(GatewayInferenceResponseRefusalDeltaEvent {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            item_id: self
                .item_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            output_index: self
                .output_index
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            content_index: self
                .content_index
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            delta: self
                .delta
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceResponseRefusalDeltaEvent> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseRefusalDeltaEvent::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseRefusalDeltaEventBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseRefusalDeltaEventBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponseRefusalDeltaEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseRefusalDeltaEvent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004483`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceResponseRefusalDeltaEventType {
    ResponseRefusalDelta,
}
impl GatewayInferenceResponseRefusalDeltaEventType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ResponseRefusalDelta => "response.refusal.delta",
        }
    }
}
impl Serialize for GatewayInferenceResponseRefusalDeltaEventType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceResponseRefusalDeltaEventType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "response.refusal.delta" => Ok(Self::ResponseRefusalDelta),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceResponseRefusalDeltaEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseRefusalDeltaEventType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004488`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseRefusalDoneEvent {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceResponseRefusalDoneEventType,
    #[serde(rename = "item_id")]
    pub item_id: String,
    #[serde(rename = "output_index")]
    pub output_index: FiniteNumber,
    #[serde(rename = "content_index")]
    pub content_index: FiniteNumber,
    #[serde(rename = "refusal")]
    pub refusal: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseRefusalDoneEvent {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "type",
            "item_id",
            "output_index",
            "content_index",
            "refusal",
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
        map.serialize_entry("item_id", &self.item_id)?;
        map.serialize_entry("output_index", &self.output_index)?;
        map.serialize_entry("content_index", &self.content_index)?;
        map.serialize_entry("refusal", &self.refusal)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceResponseRefusalDoneEvent {
    pub fn builder() -> GatewayInferenceResponseRefusalDoneEventBuilder {
        GatewayInferenceResponseRefusalDoneEventBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004488";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseRefusalDoneEventBuilder {
    r#type: Option<GatewayInferenceResponseRefusalDoneEventType>,
    item_id: Option<String>,
    output_index: Option<FiniteNumber>,
    content_index: Option<FiniteNumber>,
    refusal: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseRefusalDoneEventBuilder {
    pub fn r#type(mut self, value: GatewayInferenceResponseRefusalDoneEventType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn item_id(mut self, value: String) -> Self {
        self.item_id = Some(value);
        self
    }
    pub fn output_index(mut self, value: FiniteNumber) -> Self {
        self.output_index = Some(value);
        self
    }
    pub fn content_index(mut self, value: FiniteNumber) -> Self {
        self.content_index = Some(value);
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
    pub fn build(self) -> crate::Result<GatewayInferenceResponseRefusalDoneEvent> {
        Ok(GatewayInferenceResponseRefusalDoneEvent {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            item_id: self
                .item_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            output_index: self
                .output_index
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            content_index: self
                .content_index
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
    ) -> crate::Result<GatewayInferenceResponseRefusalDoneEvent> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseRefusalDoneEvent::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseRefusalDoneEventBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseRefusalDoneEventBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponseRefusalDoneEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseRefusalDoneEvent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004491`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceResponseRefusalDoneEventType {
    ResponseRefusalDone,
}
impl GatewayInferenceResponseRefusalDoneEventType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ResponseRefusalDone => "response.refusal.done",
        }
    }
}
impl Serialize for GatewayInferenceResponseRefusalDoneEventType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceResponseRefusalDoneEventType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "response.refusal.done" => Ok(Self::ResponseRefusalDone),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceResponseRefusalDoneEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseRefusalDoneEventType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004066`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceResponseStatus {
    Completed,
    Failed,
    InProgress,
    Incomplete,
    Unknown(String),
}
impl GatewayInferenceResponseStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Completed => "completed",
            Self::Failed => "failed",
            Self::InProgress => "in_progress",
            Self::Incomplete => "incomplete",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceResponseStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceResponseStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "completed" => Self::Completed,
            "failed" => Self::Failed,
            "in_progress" => Self::InProgress,
            "incomplete" => Self::Incomplete,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceResponseStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseStatus([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004321`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceResponseStreamEvent {
    Variant1(GatewayInferenceResponseAudioDeltaEvent),
    Variant2(GatewayInferenceResponseAudioDoneEvent),
    Variant3(GatewayInferenceResponseAudioTranscriptDeltaEvent),
    Variant4(GatewayInferenceResponseAudioTranscriptDoneEvent),
    Variant5(GatewayInferenceResponseCodeInterpreterCallCodeDeltaEvent),
    Variant6(GatewayInferenceResponseCodeInterpreterCallCodeDoneEvent),
    Variant7(GatewayInferenceResponseCodeInterpreterCallCompletedEvent),
    Variant8(GatewayInferenceResponseCodeInterpreterCallInProgressEvent),
    Variant9(GatewayInferenceResponseCodeInterpreterCallInterpretingEvent),
    Variant10(GatewayInferenceResponseCompletedEvent),
    Variant11(GatewayInferenceResponseContentPartAddedEvent),
    Variant12(GatewayInferenceResponseContentPartDoneEvent),
    Variant13(GatewayInferenceResponseCreatedEvent),
    Variant14(GatewayInferenceResponseErrorEvent),
    Variant15(GatewayInferenceResponseFileSearchCallCompletedEvent),
    Variant16(GatewayInferenceResponseFileSearchCallInProgressEvent),
    Variant17(GatewayInferenceResponseFileSearchCallSearchingEvent),
    Variant18(GatewayInferenceResponseFunctionCallArgumentsDeltaEvent),
    Variant19(GatewayInferenceResponseFunctionCallArgumentsDoneEvent),
    Variant20(GatewayInferenceResponseInProgressEvent),
    Variant21(GatewayInferenceResponseFailedEvent),
    Variant22(GatewayInferenceResponseIncompleteEvent),
    Variant23(GatewayInferenceResponseOutputItemAddedEvent),
    Variant24(GatewayInferenceResponseOutputItemDoneEvent),
    Variant25(GatewayInferenceResponseRefusalDeltaEvent),
    Variant26(GatewayInferenceResponseRefusalDoneEvent),
    Variant27(GatewayInferenceResponseTextAnnotationDeltaEvent),
    Variant28(GatewayInferenceResponseTextDeltaEvent),
    Variant29(GatewayInferenceResponseTextDoneEvent),
    Variant30(GatewayInferenceResponseWebSearchCallCompletedEvent),
    Variant31(GatewayInferenceResponseWebSearchCallInProgressEvent),
    Variant32(GatewayInferenceResponseWebSearchCallSearchingEvent),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceResponseStreamEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseStreamEvent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003929`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseText {
    #[serde(rename = "format", default)]
    pub format: Optional<GatewayInferenceTextResponseFormatConfiguration>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseText {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["format"];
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
        if !self.format.is_unset() {
            map.serialize_entry("format", &self.format)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceResponseText {
    pub fn builder() -> GatewayInferenceResponseTextBuilder {
        GatewayInferenceResponseTextBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003929";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseTextBuilder {
    format: Optional<GatewayInferenceTextResponseFormatConfiguration>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseTextBuilder {
    pub fn format(
        mut self,
        value: Optional<GatewayInferenceTextResponseFormatConfiguration>,
    ) -> Self {
        self.format = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceResponseText> {
        Ok(GatewayInferenceResponseText {
            format: self.format,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceResponseText> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseText::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseTextBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseTextBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponseText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseText([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004496`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseTextAnnotationDeltaEvent {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceResponseTextAnnotationDeltaEventType,
    #[serde(rename = "item_id")]
    pub item_id: String,
    #[serde(rename = "output_index")]
    pub output_index: FiniteNumber,
    #[serde(rename = "content_index")]
    pub content_index: FiniteNumber,
    #[serde(rename = "annotation_index")]
    pub annotation_index: FiniteNumber,
    #[serde(rename = "annotation")]
    pub annotation: GatewayInferenceAnnotation,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseTextAnnotationDeltaEvent {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "type",
            "item_id",
            "output_index",
            "content_index",
            "annotation_index",
            "annotation",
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
        map.serialize_entry("item_id", &self.item_id)?;
        map.serialize_entry("output_index", &self.output_index)?;
        map.serialize_entry("content_index", &self.content_index)?;
        map.serialize_entry("annotation_index", &self.annotation_index)?;
        map.serialize_entry("annotation", &self.annotation)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceResponseTextAnnotationDeltaEvent {
    pub fn builder() -> GatewayInferenceResponseTextAnnotationDeltaEventBuilder {
        GatewayInferenceResponseTextAnnotationDeltaEventBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004496";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseTextAnnotationDeltaEventBuilder {
    r#type: Option<GatewayInferenceResponseTextAnnotationDeltaEventType>,
    item_id: Option<String>,
    output_index: Option<FiniteNumber>,
    content_index: Option<FiniteNumber>,
    annotation_index: Option<FiniteNumber>,
    annotation: Option<GatewayInferenceAnnotation>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseTextAnnotationDeltaEventBuilder {
    pub fn r#type(mut self, value: GatewayInferenceResponseTextAnnotationDeltaEventType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn item_id(mut self, value: String) -> Self {
        self.item_id = Some(value);
        self
    }
    pub fn output_index(mut self, value: FiniteNumber) -> Self {
        self.output_index = Some(value);
        self
    }
    pub fn content_index(mut self, value: FiniteNumber) -> Self {
        self.content_index = Some(value);
        self
    }
    pub fn annotation_index(mut self, value: FiniteNumber) -> Self {
        self.annotation_index = Some(value);
        self
    }
    pub fn annotation(mut self, value: GatewayInferenceAnnotation) -> Self {
        self.annotation = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceResponseTextAnnotationDeltaEvent> {
        Ok(GatewayInferenceResponseTextAnnotationDeltaEvent {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            item_id: self
                .item_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            output_index: self
                .output_index
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            content_index: self
                .content_index
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            annotation_index: self
                .annotation_index
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            annotation: self
                .annotation
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceResponseTextAnnotationDeltaEvent> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseTextAnnotationDeltaEvent::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseTextAnnotationDeltaEventBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseTextAnnotationDeltaEventBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponseTextAnnotationDeltaEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseTextAnnotationDeltaEvent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004499`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceResponseTextAnnotationDeltaEventType {
    ResponseOutputTextAnnotationAdded,
}
impl GatewayInferenceResponseTextAnnotationDeltaEventType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ResponseOutputTextAnnotationAdded => "response.output_text.annotation.added",
        }
    }
}
impl Serialize for GatewayInferenceResponseTextAnnotationDeltaEventType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceResponseTextAnnotationDeltaEventType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "response.output_text.annotation.added" => Ok(Self::ResponseOutputTextAnnotationAdded),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceResponseTextAnnotationDeltaEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseTextAnnotationDeltaEventType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004504`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseTextDeltaEvent {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceResponseTextDeltaEventType,
    #[serde(rename = "item_id")]
    pub item_id: String,
    #[serde(rename = "output_index")]
    pub output_index: FiniteNumber,
    #[serde(rename = "content_index")]
    pub content_index: FiniteNumber,
    #[serde(rename = "delta")]
    pub delta: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseTextDeltaEvent {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "item_id", "output_index", "content_index", "delta"];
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
        map.serialize_entry("item_id", &self.item_id)?;
        map.serialize_entry("output_index", &self.output_index)?;
        map.serialize_entry("content_index", &self.content_index)?;
        map.serialize_entry("delta", &self.delta)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceResponseTextDeltaEvent {
    pub fn builder() -> GatewayInferenceResponseTextDeltaEventBuilder {
        GatewayInferenceResponseTextDeltaEventBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004504";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseTextDeltaEventBuilder {
    r#type: Option<GatewayInferenceResponseTextDeltaEventType>,
    item_id: Option<String>,
    output_index: Option<FiniteNumber>,
    content_index: Option<FiniteNumber>,
    delta: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseTextDeltaEventBuilder {
    pub fn r#type(mut self, value: GatewayInferenceResponseTextDeltaEventType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn item_id(mut self, value: String) -> Self {
        self.item_id = Some(value);
        self
    }
    pub fn output_index(mut self, value: FiniteNumber) -> Self {
        self.output_index = Some(value);
        self
    }
    pub fn content_index(mut self, value: FiniteNumber) -> Self {
        self.content_index = Some(value);
        self
    }
    pub fn delta(mut self, value: String) -> Self {
        self.delta = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceResponseTextDeltaEvent> {
        Ok(GatewayInferenceResponseTextDeltaEvent {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            item_id: self
                .item_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            output_index: self
                .output_index
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            content_index: self
                .content_index
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            delta: self
                .delta
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceResponseTextDeltaEvent> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseTextDeltaEvent::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseTextDeltaEventBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseTextDeltaEventBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponseTextDeltaEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseTextDeltaEvent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004507`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceResponseTextDeltaEventType {
    ResponseOutputTextDelta,
}
impl GatewayInferenceResponseTextDeltaEventType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ResponseOutputTextDelta => "response.output_text.delta",
        }
    }
}
impl Serialize for GatewayInferenceResponseTextDeltaEventType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceResponseTextDeltaEventType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "response.output_text.delta" => Ok(Self::ResponseOutputTextDelta),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceResponseTextDeltaEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseTextDeltaEventType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004512`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseTextDoneEvent {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceResponseTextDoneEventType,
    #[serde(rename = "item_id")]
    pub item_id: String,
    #[serde(rename = "output_index")]
    pub output_index: FiniteNumber,
    #[serde(rename = "content_index")]
    pub content_index: FiniteNumber,
    #[serde(rename = "text")]
    pub text: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseTextDoneEvent {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "item_id", "output_index", "content_index", "text"];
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
        map.serialize_entry("item_id", &self.item_id)?;
        map.serialize_entry("output_index", &self.output_index)?;
        map.serialize_entry("content_index", &self.content_index)?;
        map.serialize_entry("text", &self.text)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceResponseTextDoneEvent {
    pub fn builder() -> GatewayInferenceResponseTextDoneEventBuilder {
        GatewayInferenceResponseTextDoneEventBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004512";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseTextDoneEventBuilder {
    r#type: Option<GatewayInferenceResponseTextDoneEventType>,
    item_id: Option<String>,
    output_index: Option<FiniteNumber>,
    content_index: Option<FiniteNumber>,
    text: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseTextDoneEventBuilder {
    pub fn r#type(mut self, value: GatewayInferenceResponseTextDoneEventType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn item_id(mut self, value: String) -> Self {
        self.item_id = Some(value);
        self
    }
    pub fn output_index(mut self, value: FiniteNumber) -> Self {
        self.output_index = Some(value);
        self
    }
    pub fn content_index(mut self, value: FiniteNumber) -> Self {
        self.content_index = Some(value);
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
    pub fn build(self) -> crate::Result<GatewayInferenceResponseTextDoneEvent> {
        Ok(GatewayInferenceResponseTextDoneEvent {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            item_id: self
                .item_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            output_index: self
                .output_index
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            content_index: self
                .content_index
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
    ) -> crate::Result<GatewayInferenceResponseTextDoneEvent> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseTextDoneEvent::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseTextDoneEventBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseTextDoneEventBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponseTextDoneEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseTextDoneEvent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004515`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceResponseTextDoneEventType {
    ResponseOutputTextDone,
}
impl GatewayInferenceResponseTextDoneEventType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ResponseOutputTextDone => "response.output_text.done",
        }
    }
}
impl Serialize for GatewayInferenceResponseTextDoneEventType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceResponseTextDoneEventType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "response.output_text.done" => Ok(Self::ResponseOutputTextDone),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceResponseTextDoneEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseTextDoneEventType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004039`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceResponseToolChoice {
    Variant1(GatewayInferenceToolChoiceOptions),
    Variant2(GatewayInferenceToolChoiceTypes),
    Variant3(GatewayInferenceToolChoiceFunction),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceResponseToolChoice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseToolChoice([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004060`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceResponseTruncation {
    Auto,
    Disabled,
    Unknown(String),
}
impl GatewayInferenceResponseTruncation {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Auto => "auto",
            Self::Disabled => "disabled",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceResponseTruncation {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceResponseTruncation {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "auto" => Self::Auto,
            "disabled" => Self::Disabled,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceResponseTruncation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseTruncation([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004307`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceResponseUsage(Nullable<GatewayInferenceResponseUsageValueValue>);
impl GatewayInferenceResponseUsage {
    pub fn new(value: Nullable<GatewayInferenceResponseUsageValueValue>) -> Self {
        Self(value)
    }
    pub fn as_inner(&self) -> &Nullable<GatewayInferenceResponseUsageValueValue> {
        &self.0
    }
    pub fn into_inner(self) -> Nullable<GatewayInferenceResponseUsageValueValue> {
        self.0
    }
}
impl fmt::Debug for GatewayInferenceResponseUsage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseUsage([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004309`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseUsageValueValue {
    #[serde(rename = "input_tokens")]
    pub input_tokens: FiniteNumber,
    #[serde(rename = "input_tokens_details")]
    pub input_tokens_details: GatewayInferenceResponseUsageValueValueInputTokensDetails,
    #[serde(rename = "output_tokens")]
    pub output_tokens: FiniteNumber,
    #[serde(rename = "output_tokens_details")]
    pub output_tokens_details: GatewayInferenceResponseUsageValueValueOutputTokensDetails,
    #[serde(rename = "total_tokens")]
    pub total_tokens: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseUsageValueValue {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "input_tokens",
            "input_tokens_details",
            "output_tokens",
            "output_tokens_details",
            "total_tokens",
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
        map.serialize_entry("input_tokens", &self.input_tokens)?;
        map.serialize_entry("input_tokens_details", &self.input_tokens_details)?;
        map.serialize_entry("output_tokens", &self.output_tokens)?;
        map.serialize_entry("output_tokens_details", &self.output_tokens_details)?;
        map.serialize_entry("total_tokens", &self.total_tokens)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceResponseUsageValueValue {
    pub fn builder() -> GatewayInferenceResponseUsageValueValueBuilder {
        GatewayInferenceResponseUsageValueValueBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004309";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseUsageValueValueBuilder {
    input_tokens: Option<FiniteNumber>,
    input_tokens_details: Option<GatewayInferenceResponseUsageValueValueInputTokensDetails>,
    output_tokens: Option<FiniteNumber>,
    output_tokens_details: Option<GatewayInferenceResponseUsageValueValueOutputTokensDetails>,
    total_tokens: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseUsageValueValueBuilder {
    pub fn input_tokens(mut self, value: FiniteNumber) -> Self {
        self.input_tokens = Some(value);
        self
    }
    pub fn input_tokens_details(
        mut self,
        value: GatewayInferenceResponseUsageValueValueInputTokensDetails,
    ) -> Self {
        self.input_tokens_details = Some(value);
        self
    }
    pub fn output_tokens(mut self, value: FiniteNumber) -> Self {
        self.output_tokens = Some(value);
        self
    }
    pub fn output_tokens_details(
        mut self,
        value: GatewayInferenceResponseUsageValueValueOutputTokensDetails,
    ) -> Self {
        self.output_tokens_details = Some(value);
        self
    }
    pub fn total_tokens(mut self, value: FiniteNumber) -> Self {
        self.total_tokens = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceResponseUsageValueValue> {
        Ok(GatewayInferenceResponseUsageValueValue {
            input_tokens: self
                .input_tokens
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            input_tokens_details: self
                .input_tokens_details
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            output_tokens: self
                .output_tokens
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            output_tokens_details: self
                .output_tokens_details
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total_tokens: self
                .total_tokens
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceResponseUsageValueValue> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseUsageValueValue::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseUsageValueValueBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseUsageValueValueBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponseUsageValueValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseUsageValueValue([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004312`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseUsageValueValueInputTokensDetails {
    #[serde(rename = "cached_tokens")]
    pub cached_tokens: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseUsageValueValueInputTokensDetails {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["cached_tokens"];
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
        map.serialize_entry("cached_tokens", &self.cached_tokens)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceResponseUsageValueValueInputTokensDetails {
    pub fn builder() -> GatewayInferenceResponseUsageValueValueInputTokensDetailsBuilder {
        GatewayInferenceResponseUsageValueValueInputTokensDetailsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004312";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseUsageValueValueInputTokensDetailsBuilder {
    cached_tokens: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseUsageValueValueInputTokensDetailsBuilder {
    pub fn cached_tokens(mut self, value: FiniteNumber) -> Self {
        self.cached_tokens = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceResponseUsageValueValueInputTokensDetails> {
        Ok(GatewayInferenceResponseUsageValueValueInputTokensDetails {
            cached_tokens: self
                .cached_tokens
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceResponseUsageValueValueInputTokensDetails> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseUsageValueValueInputTokensDetails::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseUsageValueValueInputTokensDetailsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseUsageValueValueInputTokensDetailsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponseUsageValueValueInputTokensDetails {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseUsageValueValueInputTokensDetails([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004316`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseUsageValueValueOutputTokensDetails {
    #[serde(rename = "reasoning_tokens")]
    pub reasoning_tokens: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseUsageValueValueOutputTokensDetails {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["reasoning_tokens"];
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
        map.serialize_entry("reasoning_tokens", &self.reasoning_tokens)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceResponseUsageValueValueOutputTokensDetails {
    pub fn builder() -> GatewayInferenceResponseUsageValueValueOutputTokensDetailsBuilder {
        GatewayInferenceResponseUsageValueValueOutputTokensDetailsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004316";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseUsageValueValueOutputTokensDetailsBuilder {
    reasoning_tokens: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseUsageValueValueOutputTokensDetailsBuilder {
    pub fn reasoning_tokens(mut self, value: FiniteNumber) -> Self {
        self.reasoning_tokens = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceResponseUsageValueValueOutputTokensDetails> {
        Ok(GatewayInferenceResponseUsageValueValueOutputTokensDetails {
            reasoning_tokens: self
                .reasoning_tokens
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceResponseUsageValueValueOutputTokensDetails> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseUsageValueValueOutputTokensDetails::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseUsageValueValueOutputTokensDetailsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseUsageValueValueOutputTokensDetailsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponseUsageValueValueOutputTokensDetails {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseUsageValueValueOutputTokensDetails([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004520`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseWebSearchCallCompletedEvent {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceResponseWebSearchCallCompletedEventType,
    #[serde(rename = "output_index")]
    pub output_index: FiniteNumber,
    #[serde(rename = "item_id")]
    pub item_id: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseWebSearchCallCompletedEvent {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "output_index", "item_id"];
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
        map.serialize_entry("output_index", &self.output_index)?;
        map.serialize_entry("item_id", &self.item_id)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceResponseWebSearchCallCompletedEvent {
    pub fn builder() -> GatewayInferenceResponseWebSearchCallCompletedEventBuilder {
        GatewayInferenceResponseWebSearchCallCompletedEventBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004520";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseWebSearchCallCompletedEventBuilder {
    r#type: Option<GatewayInferenceResponseWebSearchCallCompletedEventType>,
    output_index: Option<FiniteNumber>,
    item_id: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseWebSearchCallCompletedEventBuilder {
    pub fn r#type(
        mut self,
        value: GatewayInferenceResponseWebSearchCallCompletedEventType,
    ) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn output_index(mut self, value: FiniteNumber) -> Self {
        self.output_index = Some(value);
        self
    }
    pub fn item_id(mut self, value: String) -> Self {
        self.item_id = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceResponseWebSearchCallCompletedEvent> {
        Ok(GatewayInferenceResponseWebSearchCallCompletedEvent {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            output_index: self
                .output_index
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            item_id: self
                .item_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceResponseWebSearchCallCompletedEvent> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseWebSearchCallCompletedEvent::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseWebSearchCallCompletedEventBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseWebSearchCallCompletedEventBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponseWebSearchCallCompletedEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseWebSearchCallCompletedEvent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004523`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceResponseWebSearchCallCompletedEventType {
    ResponseWebSearchCallCompleted,
}
impl GatewayInferenceResponseWebSearchCallCompletedEventType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ResponseWebSearchCallCompleted => "response.web_search_call.completed",
        }
    }
}
impl Serialize for GatewayInferenceResponseWebSearchCallCompletedEventType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceResponseWebSearchCallCompletedEventType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "response.web_search_call.completed" => Ok(Self::ResponseWebSearchCallCompleted),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceResponseWebSearchCallCompletedEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseWebSearchCallCompletedEventType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004526`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseWebSearchCallInProgressEvent {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceResponseWebSearchCallInProgressEventType,
    #[serde(rename = "output_index")]
    pub output_index: FiniteNumber,
    #[serde(rename = "item_id")]
    pub item_id: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseWebSearchCallInProgressEvent {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "output_index", "item_id"];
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
        map.serialize_entry("output_index", &self.output_index)?;
        map.serialize_entry("item_id", &self.item_id)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceResponseWebSearchCallInProgressEvent {
    pub fn builder() -> GatewayInferenceResponseWebSearchCallInProgressEventBuilder {
        GatewayInferenceResponseWebSearchCallInProgressEventBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004526";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseWebSearchCallInProgressEventBuilder {
    r#type: Option<GatewayInferenceResponseWebSearchCallInProgressEventType>,
    output_index: Option<FiniteNumber>,
    item_id: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseWebSearchCallInProgressEventBuilder {
    pub fn r#type(
        mut self,
        value: GatewayInferenceResponseWebSearchCallInProgressEventType,
    ) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn output_index(mut self, value: FiniteNumber) -> Self {
        self.output_index = Some(value);
        self
    }
    pub fn item_id(mut self, value: String) -> Self {
        self.item_id = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceResponseWebSearchCallInProgressEvent> {
        Ok(GatewayInferenceResponseWebSearchCallInProgressEvent {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            output_index: self
                .output_index
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            item_id: self
                .item_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceResponseWebSearchCallInProgressEvent> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseWebSearchCallInProgressEvent::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseWebSearchCallInProgressEventBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseWebSearchCallInProgressEventBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponseWebSearchCallInProgressEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseWebSearchCallInProgressEvent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004529`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceResponseWebSearchCallInProgressEventType {
    ResponseWebSearchCallInProgress,
}
impl GatewayInferenceResponseWebSearchCallInProgressEventType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ResponseWebSearchCallInProgress => "response.web_search_call.in_progress",
        }
    }
}
impl Serialize for GatewayInferenceResponseWebSearchCallInProgressEventType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceResponseWebSearchCallInProgressEventType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "response.web_search_call.in_progress" => Ok(Self::ResponseWebSearchCallInProgress),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceResponseWebSearchCallInProgressEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseWebSearchCallInProgressEventType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004532`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceResponseWebSearchCallSearchingEvent {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceResponseWebSearchCallSearchingEventType,
    #[serde(rename = "output_index")]
    pub output_index: FiniteNumber,
    #[serde(rename = "item_id")]
    pub item_id: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceResponseWebSearchCallSearchingEvent {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "output_index", "item_id"];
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
        map.serialize_entry("output_index", &self.output_index)?;
        map.serialize_entry("item_id", &self.item_id)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceResponseWebSearchCallSearchingEvent {
    pub fn builder() -> GatewayInferenceResponseWebSearchCallSearchingEventBuilder {
        GatewayInferenceResponseWebSearchCallSearchingEventBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004532";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceResponseWebSearchCallSearchingEventBuilder {
    r#type: Option<GatewayInferenceResponseWebSearchCallSearchingEventType>,
    output_index: Option<FiniteNumber>,
    item_id: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceResponseWebSearchCallSearchingEventBuilder {
    pub fn r#type(
        mut self,
        value: GatewayInferenceResponseWebSearchCallSearchingEventType,
    ) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn output_index(mut self, value: FiniteNumber) -> Self {
        self.output_index = Some(value);
        self
    }
    pub fn item_id(mut self, value: String) -> Self {
        self.item_id = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceResponseWebSearchCallSearchingEvent> {
        Ok(GatewayInferenceResponseWebSearchCallSearchingEvent {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            output_index: self
                .output_index
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            item_id: self
                .item_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceResponseWebSearchCallSearchingEvent> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceResponseWebSearchCallSearchingEvent::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceResponseWebSearchCallSearchingEventBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseWebSearchCallSearchingEventBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceResponseWebSearchCallSearchingEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseWebSearchCallSearchingEvent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004535`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceResponseWebSearchCallSearchingEventType {
    ResponseWebSearchCallSearching,
}
impl GatewayInferenceResponseWebSearchCallSearchingEventType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ResponseWebSearchCallSearching => "response.web_search_call.searching",
        }
    }
}
impl Serialize for GatewayInferenceResponseWebSearchCallSearchingEventType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceResponseWebSearchCallSearchingEventType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "response.web_search_call.searching" => Ok(Self::ResponseWebSearchCallSearching),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceResponseWebSearchCallSearchingEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceResponseWebSearchCallSearchingEventType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004256`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceScreenshot {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceScreenshotType,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceScreenshot {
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
impl GatewayInferenceScreenshot {
    pub fn builder() -> GatewayInferenceScreenshotBuilder {
        GatewayInferenceScreenshotBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004256";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceScreenshotBuilder {
    r#type: Option<GatewayInferenceScreenshotType>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceScreenshotBuilder {
    pub fn r#type(mut self, value: GatewayInferenceScreenshotType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceScreenshot> {
        Ok(GatewayInferenceScreenshot {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceScreenshot> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceScreenshot::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceScreenshotBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceScreenshotBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceScreenshot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceScreenshot([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004259`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceScreenshotType {
    Screenshot,
}
impl GatewayInferenceScreenshotType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Screenshot => "screenshot",
        }
    }
}
impl Serialize for GatewayInferenceScreenshotType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceScreenshotType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "screenshot" => Ok(Self::Screenshot),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceScreenshotType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceScreenshotType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004260`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceScroll {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceScrollType,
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
impl Serialize for GatewayInferenceScroll {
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
impl GatewayInferenceScroll {
    pub fn builder() -> GatewayInferenceScrollBuilder {
        GatewayInferenceScrollBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004260";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceScrollBuilder {
    r#type: Option<GatewayInferenceScrollType>,
    x: Option<FiniteNumber>,
    y: Option<FiniteNumber>,
    scroll_x: Option<FiniteNumber>,
    scroll_y: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceScrollBuilder {
    pub fn r#type(mut self, value: GatewayInferenceScrollType) -> Self {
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
    pub fn build(self) -> crate::Result<GatewayInferenceScroll> {
        Ok(GatewayInferenceScroll {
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
    ) -> crate::Result<GatewayInferenceScroll> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceScroll::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceScrollBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceScrollBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceScroll {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceScroll([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004263`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceScrollType {
    Scroll,
}
impl GatewayInferenceScrollType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Scroll => "scroll",
        }
    }
}
impl Serialize for GatewayInferenceScrollType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceScrollType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "scroll" => Ok(Self::Scroll),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceScrollType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceScrollType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005536`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceStaticChunkingStrategy {
    #[serde(rename = "max_chunk_size_tokens")]
    pub max_chunk_size_tokens: GatewayInferenceStaticChunkingStrategyMaxChunkSizeTokens,
    #[serde(rename = "chunk_overlap_tokens")]
    pub chunk_overlap_tokens: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceStaticChunkingStrategy {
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
impl GatewayInferenceStaticChunkingStrategy {
    pub fn builder() -> GatewayInferenceStaticChunkingStrategyBuilder {
        GatewayInferenceStaticChunkingStrategyBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005536";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceStaticChunkingStrategyBuilder {
    max_chunk_size_tokens: Option<GatewayInferenceStaticChunkingStrategyMaxChunkSizeTokens>,
    chunk_overlap_tokens: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceStaticChunkingStrategyBuilder {
    pub fn max_chunk_size_tokens(
        mut self,
        value: GatewayInferenceStaticChunkingStrategyMaxChunkSizeTokens,
    ) -> Self {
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
    pub fn build(self) -> crate::Result<GatewayInferenceStaticChunkingStrategy> {
        Ok(GatewayInferenceStaticChunkingStrategy {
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
    ) -> crate::Result<GatewayInferenceStaticChunkingStrategy> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceStaticChunkingStrategy::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceStaticChunkingStrategyBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceStaticChunkingStrategyBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceStaticChunkingStrategy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceStaticChunkingStrategy([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005539`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceStaticChunkingStrategyMaxChunkSizeTokens {
    Variant1(GatewayInferenceStaticChunkingStrategyMaxChunkSizeTokensVariant1),
    Variant2(GatewayInferenceStaticChunkingStrategyMaxChunkSizeTokensVariant2),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceStaticChunkingStrategyMaxChunkSizeTokens {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceStaticChunkingStrategyMaxChunkSizeTokens([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005540`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize)]
#[serde(transparent)]
pub struct GatewayInferenceStaticChunkingStrategyMaxChunkSizeTokensVariant1(FiniteNumber);
impl GatewayInferenceStaticChunkingStrategyMaxChunkSizeTokensVariant1 {
    pub fn new(value: FiniteNumber) -> crate::Result<Self> {
        crate::validation::parse(
            "s005540",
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
impl<'de> Deserialize<'de> for GatewayInferenceStaticChunkingStrategyMaxChunkSizeTokensVariant1 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = FiniteNumber::deserialize(d)?;
        Self::new(value).map_err(|_| serde::de::Error::custom("number contract mismatch"))
    }
}
impl fmt::Debug for GatewayInferenceStaticChunkingStrategyMaxChunkSizeTokensVariant1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceStaticChunkingStrategyMaxChunkSizeTokensVariant1([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005541`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize)]
#[serde(transparent)]
pub struct GatewayInferenceStaticChunkingStrategyMaxChunkSizeTokensVariant2(FiniteNumber);
impl GatewayInferenceStaticChunkingStrategyMaxChunkSizeTokensVariant2 {
    pub fn new(value: FiniteNumber) -> crate::Result<Self> {
        if value.as_f64() == Some(0.0) {
            Ok(Self(value))
        } else {
            Err(crate::Error::new(crate::ErrorKind::Validation))
        }
    }
    pub fn as_inner(&self) -> &FiniteNumber {
        &self.0
    }
    pub fn into_inner(self) -> FiniteNumber {
        self.0
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceStaticChunkingStrategyMaxChunkSizeTokensVariant2 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = FiniteNumber::deserialize(d)?;
        Self::new(value).map_err(|_| serde::de::Error::custom("literal value mismatch"))
    }
}
impl fmt::Debug for GatewayInferenceStaticChunkingStrategyMaxChunkSizeTokensVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceStaticChunkingStrategyMaxChunkSizeTokensVariant2([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005532`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceStaticChunkingStrategyResponseParam {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceStaticChunkingStrategyResponseParamType,
    #[serde(rename = "static")]
    pub r#static: GatewayInferenceStaticChunkingStrategy,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceStaticChunkingStrategyResponseParam {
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
impl GatewayInferenceStaticChunkingStrategyResponseParam {
    pub fn builder() -> GatewayInferenceStaticChunkingStrategyResponseParamBuilder {
        GatewayInferenceStaticChunkingStrategyResponseParamBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005532";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceStaticChunkingStrategyResponseParamBuilder {
    r#type: Option<GatewayInferenceStaticChunkingStrategyResponseParamType>,
    r#static: Option<GatewayInferenceStaticChunkingStrategy>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceStaticChunkingStrategyResponseParamBuilder {
    pub fn r#type(
        mut self,
        value: GatewayInferenceStaticChunkingStrategyResponseParamType,
    ) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn r#static(mut self, value: GatewayInferenceStaticChunkingStrategy) -> Self {
        self.r#static = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceStaticChunkingStrategyResponseParam> {
        Ok(GatewayInferenceStaticChunkingStrategyResponseParam {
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
    ) -> crate::Result<GatewayInferenceStaticChunkingStrategyResponseParam> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceStaticChunkingStrategyResponseParam::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceStaticChunkingStrategyResponseParamBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceStaticChunkingStrategyResponseParamBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceStaticChunkingStrategyResponseParam {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceStaticChunkingStrategyResponseParam([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005535`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceStaticChunkingStrategyResponseParamType {
    Static,
}
impl GatewayInferenceStaticChunkingStrategyResponseParamType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Static => "static",
        }
    }
}
impl Serialize for GatewayInferenceStaticChunkingStrategyResponseParamType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceStaticChunkingStrategyResponseParamType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "static" => Ok(Self::Static),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceStaticChunkingStrategyResponseParamType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceStaticChunkingStrategyResponseParamType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003932`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceTextResponseFormatConfiguration {
    Variant1(GatewayInferenceResponseFormatText),
    Variant2(GatewayInferenceTextResponseFormatJsonSchema),
    Variant3(GatewayInferenceResponseFormatJsonObject),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceTextResponseFormatConfiguration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceTextResponseFormatConfiguration([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003934`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceTextResponseFormatJsonSchema {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceTextResponseFormatJsonSchemaType,
    #[serde(rename = "description", default)]
    pub description: Optional<String>,
    #[serde(rename = "name", default)]
    pub name: Optional<String>,
    #[serde(rename = "schema")]
    pub schema: GatewayInferenceResponseFormatJsonSchemaSchema,
    #[serde(rename = "strict", default)]
    pub strict: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceTextResponseFormatJsonSchema {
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
impl GatewayInferenceTextResponseFormatJsonSchema {
    pub fn builder() -> GatewayInferenceTextResponseFormatJsonSchemaBuilder {
        GatewayInferenceTextResponseFormatJsonSchemaBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003934";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceTextResponseFormatJsonSchemaBuilder {
    r#type: Option<GatewayInferenceTextResponseFormatJsonSchemaType>,
    description: Optional<String>,
    name: Optional<String>,
    schema: Option<GatewayInferenceResponseFormatJsonSchemaSchema>,
    strict: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceTextResponseFormatJsonSchemaBuilder {
    pub fn r#type(mut self, value: GatewayInferenceTextResponseFormatJsonSchemaType) -> Self {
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
    pub fn schema(mut self, value: GatewayInferenceResponseFormatJsonSchemaSchema) -> Self {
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
    pub fn build(self) -> crate::Result<GatewayInferenceTextResponseFormatJsonSchema> {
        Ok(GatewayInferenceTextResponseFormatJsonSchema {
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
    ) -> crate::Result<GatewayInferenceTextResponseFormatJsonSchema> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceTextResponseFormatJsonSchema::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceTextResponseFormatJsonSchemaBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceTextResponseFormatJsonSchemaBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceTextResponseFormatJsonSchema {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceTextResponseFormatJsonSchema([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003937`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceTextResponseFormatJsonSchemaType {
    JsonSchema,
}
impl GatewayInferenceTextResponseFormatJsonSchemaType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::JsonSchema => "json_schema",
        }
    }
}
impl Serialize for GatewayInferenceTextResponseFormatJsonSchemaType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceTextResponseFormatJsonSchemaType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "json_schema" => Ok(Self::JsonSchema),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceTextResponseFormatJsonSchemaType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceTextResponseFormatJsonSchemaType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003946`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceTool {
    Variant1(GatewayInferenceFileSearchTool),
    Variant2(GatewayInferenceFunctionTool),
    Variant3(GatewayInferenceComputerTool),
    Variant4(GatewayInferenceWebSearchTool),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceTool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceTool([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004053`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceToolChoiceFunction {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceToolChoiceFunctionType,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceToolChoiceFunction {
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
impl GatewayInferenceToolChoiceFunction {
    pub fn builder() -> GatewayInferenceToolChoiceFunctionBuilder {
        GatewayInferenceToolChoiceFunctionBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004053";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceToolChoiceFunctionBuilder {
    r#type: Option<GatewayInferenceToolChoiceFunctionType>,
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceToolChoiceFunctionBuilder {
    pub fn r#type(mut self, value: GatewayInferenceToolChoiceFunctionType) -> Self {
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
    pub fn build(self) -> crate::Result<GatewayInferenceToolChoiceFunction> {
        Ok(GatewayInferenceToolChoiceFunction {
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
    ) -> crate::Result<GatewayInferenceToolChoiceFunction> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceToolChoiceFunction::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceToolChoiceFunctionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceToolChoiceFunctionBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceToolChoiceFunction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceToolChoiceFunction([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004056`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceToolChoiceFunctionType {
    Function,
}
impl GatewayInferenceToolChoiceFunctionType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Function => "function",
        }
    }
}
impl Serialize for GatewayInferenceToolChoiceFunctionType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceToolChoiceFunctionType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "function" => Ok(Self::Function),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceToolChoiceFunctionType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceToolChoiceFunctionType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004040`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceToolChoiceOptions {
    None,
    Auto,
    Required,
    Unknown(String),
}
impl GatewayInferenceToolChoiceOptions {
    pub fn as_str(&self) -> &str {
        match self {
            Self::None => "none",
            Self::Auto => "auto",
            Self::Required => "required",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceToolChoiceOptions {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceToolChoiceOptions {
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
impl fmt::Debug for GatewayInferenceToolChoiceOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceToolChoiceOptions([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004045`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceToolChoiceTypes {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceToolChoiceTypesType,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceToolChoiceTypes {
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
impl GatewayInferenceToolChoiceTypes {
    pub fn builder() -> GatewayInferenceToolChoiceTypesBuilder {
        GatewayInferenceToolChoiceTypesBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004045";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceToolChoiceTypesBuilder {
    r#type: Option<GatewayInferenceToolChoiceTypesType>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceToolChoiceTypesBuilder {
    pub fn r#type(mut self, value: GatewayInferenceToolChoiceTypesType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceToolChoiceTypes> {
        Ok(GatewayInferenceToolChoiceTypes {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceToolChoiceTypes> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceToolChoiceTypes::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceToolChoiceTypesBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceToolChoiceTypesBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceToolChoiceTypes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceToolChoiceTypes([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004048`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceToolChoiceTypesType {
    FileSearch,
    WebSearchPreview,
    ComputerUsePreview,
    WebSearchPreview20250311,
    Unknown(String),
}
impl GatewayInferenceToolChoiceTypesType {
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
impl Serialize for GatewayInferenceToolChoiceTypesType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceToolChoiceTypesType {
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
impl fmt::Debug for GatewayInferenceToolChoiceTypesType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceToolChoiceTypesType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004819`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceTranscriptionSegment {
    #[serde(rename = "id")]
    pub id: FiniteNumber,
    #[serde(rename = "seek")]
    pub seek: FiniteNumber,
    #[serde(rename = "start")]
    pub start: FiniteNumber,
    #[serde(rename = "end")]
    pub end: FiniteNumber,
    #[serde(rename = "text")]
    pub text: String,
    #[serde(rename = "tokens")]
    pub tokens: Vec<FiniteNumber>,
    #[serde(rename = "temperature")]
    pub temperature: FiniteNumber,
    #[serde(rename = "avg_logprob")]
    pub avg_logprob: FiniteNumber,
    #[serde(rename = "compression_ratio")]
    pub compression_ratio: FiniteNumber,
    #[serde(rename = "no_speech_prob")]
    pub no_speech_prob: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceTranscriptionSegment {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "seek",
            "start",
            "end",
            "text",
            "tokens",
            "temperature",
            "avg_logprob",
            "compression_ratio",
            "no_speech_prob",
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
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("seek", &self.seek)?;
        map.serialize_entry("start", &self.start)?;
        map.serialize_entry("end", &self.end)?;
        map.serialize_entry("text", &self.text)?;
        map.serialize_entry("tokens", &self.tokens)?;
        map.serialize_entry("temperature", &self.temperature)?;
        map.serialize_entry("avg_logprob", &self.avg_logprob)?;
        map.serialize_entry("compression_ratio", &self.compression_ratio)?;
        map.serialize_entry("no_speech_prob", &self.no_speech_prob)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceTranscriptionSegment {
    pub fn builder() -> GatewayInferenceTranscriptionSegmentBuilder {
        GatewayInferenceTranscriptionSegmentBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004819";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceTranscriptionSegmentBuilder {
    id: Option<FiniteNumber>,
    seek: Option<FiniteNumber>,
    start: Option<FiniteNumber>,
    end: Option<FiniteNumber>,
    text: Option<String>,
    tokens: Option<Vec<FiniteNumber>>,
    temperature: Option<FiniteNumber>,
    avg_logprob: Option<FiniteNumber>,
    compression_ratio: Option<FiniteNumber>,
    no_speech_prob: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceTranscriptionSegmentBuilder {
    pub fn id(mut self, value: FiniteNumber) -> Self {
        self.id = Some(value);
        self
    }
    pub fn seek(mut self, value: FiniteNumber) -> Self {
        self.seek = Some(value);
        self
    }
    pub fn start(mut self, value: FiniteNumber) -> Self {
        self.start = Some(value);
        self
    }
    pub fn end(mut self, value: FiniteNumber) -> Self {
        self.end = Some(value);
        self
    }
    pub fn text(mut self, value: String) -> Self {
        self.text = Some(value);
        self
    }
    pub fn tokens(mut self, value: Vec<FiniteNumber>) -> Self {
        self.tokens = Some(value);
        self
    }
    pub fn temperature(mut self, value: FiniteNumber) -> Self {
        self.temperature = Some(value);
        self
    }
    pub fn avg_logprob(mut self, value: FiniteNumber) -> Self {
        self.avg_logprob = Some(value);
        self
    }
    pub fn compression_ratio(mut self, value: FiniteNumber) -> Self {
        self.compression_ratio = Some(value);
        self
    }
    pub fn no_speech_prob(mut self, value: FiniteNumber) -> Self {
        self.no_speech_prob = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceTranscriptionSegment> {
        Ok(GatewayInferenceTranscriptionSegment {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            seek: self
                .seek
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            start: self
                .start
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            end: self
                .end
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            text: self
                .text
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tokens: self
                .tokens
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            temperature: self
                .temperature
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            avg_logprob: self
                .avg_logprob
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            compression_ratio: self
                .compression_ratio
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            no_speech_prob: self
                .no_speech_prob
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceTranscriptionSegment> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceTranscriptionSegment::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceTranscriptionSegmentBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceTranscriptionSegmentBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceTranscriptionSegment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceTranscriptionSegment([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004811`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceTranscriptionWord {
    #[serde(rename = "word")]
    pub word: String,
    #[serde(rename = "start")]
    pub start: FiniteNumber,
    #[serde(rename = "end")]
    pub end: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceTranscriptionWord {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["word", "start", "end"];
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
        map.serialize_entry("word", &self.word)?;
        map.serialize_entry("start", &self.start)?;
        map.serialize_entry("end", &self.end)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceTranscriptionWord {
    pub fn builder() -> GatewayInferenceTranscriptionWordBuilder {
        GatewayInferenceTranscriptionWordBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004811";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceTranscriptionWordBuilder {
    word: Option<String>,
    start: Option<FiniteNumber>,
    end: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceTranscriptionWordBuilder {
    pub fn word(mut self, value: String) -> Self {
        self.word = Some(value);
        self
    }
    pub fn start(mut self, value: FiniteNumber) -> Self {
        self.start = Some(value);
        self
    }
    pub fn end(mut self, value: FiniteNumber) -> Self {
        self.end = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceTranscriptionWord> {
        Ok(GatewayInferenceTranscriptionWord {
            word: self
                .word
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            start: self
                .start
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            end: self
                .end
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceTranscriptionWord> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceTranscriptionWord::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceTranscriptionWordBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceTranscriptionWordBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceTranscriptionWord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceTranscriptionWord([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004268`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceType {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceTypeType,
    #[serde(rename = "text")]
    pub text: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceType {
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
impl GatewayInferenceType {
    pub fn builder() -> GatewayInferenceTypeBuilder {
        GatewayInferenceTypeBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004268";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceTypeBuilder {
    r#type: Option<GatewayInferenceTypeType>,
    text: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceTypeBuilder {
    pub fn r#type(mut self, value: GatewayInferenceTypeType) -> Self {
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
    pub fn build(self) -> crate::Result<GatewayInferenceType> {
        Ok(GatewayInferenceType {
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
    ) -> crate::Result<GatewayInferenceType> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceType::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceTypeBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceTypeBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004271`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceTypeType {
    Type,
}
impl GatewayInferenceTypeType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Type => "type",
        }
    }
}
impl Serialize for GatewayInferenceTypeType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceTypeType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "type" => Ok(Self::Type),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceTypeType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceTypeType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004130`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceUrlCitation {
    #[serde(rename = "url")]
    pub url: String,
    #[serde(rename = "title")]
    pub title: String,
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceUrlCitationType,
    #[serde(rename = "start_index")]
    pub start_index: FiniteNumber,
    #[serde(rename = "end_index")]
    pub end_index: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceUrlCitation {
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
impl GatewayInferenceUrlCitation {
    pub fn builder() -> GatewayInferenceUrlCitationBuilder {
        GatewayInferenceUrlCitationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004130";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceUrlCitationBuilder {
    url: Option<String>,
    title: Option<String>,
    r#type: Option<GatewayInferenceUrlCitationType>,
    start_index: Option<FiniteNumber>,
    end_index: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceUrlCitationBuilder {
    pub fn url(mut self, value: String) -> Self {
        self.url = Some(value);
        self
    }
    pub fn title(mut self, value: String) -> Self {
        self.title = Some(value);
        self
    }
    pub fn r#type(mut self, value: GatewayInferenceUrlCitationType) -> Self {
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
    pub fn build(self) -> crate::Result<GatewayInferenceUrlCitation> {
        Ok(GatewayInferenceUrlCitation {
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
    ) -> crate::Result<GatewayInferenceUrlCitation> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceUrlCitation::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceUrlCitationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceUrlCitationBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceUrlCitation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceUrlCitation([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004135`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceUrlCitationType {
    UrlCitation,
}
impl GatewayInferenceUrlCitationType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::UrlCitation => "url_citation",
        }
    }
}
impl Serialize for GatewayInferenceUrlCitationType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceUrlCitationType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "url_citation" => Ok(Self::UrlCitation),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceUrlCitationType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceUrlCitationType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005415`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceVectorStoreExpirationAfter {
    #[serde(rename = "anchor")]
    pub anchor: GatewayInferenceVectorStoreExpirationAfterAnchor,
    #[serde(rename = "days")]
    pub days: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceVectorStoreExpirationAfter {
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
impl GatewayInferenceVectorStoreExpirationAfter {
    pub fn builder() -> GatewayInferenceVectorStoreExpirationAfterBuilder {
        GatewayInferenceVectorStoreExpirationAfterBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005415";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceVectorStoreExpirationAfterBuilder {
    anchor: Option<GatewayInferenceVectorStoreExpirationAfterAnchor>,
    days: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceVectorStoreExpirationAfterBuilder {
    pub fn anchor(mut self, value: GatewayInferenceVectorStoreExpirationAfterAnchor) -> Self {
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
    pub fn build(self) -> crate::Result<GatewayInferenceVectorStoreExpirationAfter> {
        Ok(GatewayInferenceVectorStoreExpirationAfter {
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
    ) -> crate::Result<GatewayInferenceVectorStoreExpirationAfter> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceVectorStoreExpirationAfter::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceVectorStoreExpirationAfterBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceVectorStoreExpirationAfterBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceVectorStoreExpirationAfter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceVectorStoreExpirationAfter([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005418`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceVectorStoreExpirationAfterAnchor {
    LastActiveAt,
}
impl GatewayInferenceVectorStoreExpirationAfterAnchor {
    pub fn as_str(&self) -> &str {
        match self {
            Self::LastActiveAt => "last_active_at",
        }
    }
}
impl Serialize for GatewayInferenceVectorStoreExpirationAfterAnchor {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceVectorStoreExpirationAfterAnchor {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "last_active_at" => Ok(Self::LastActiveAt),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceVectorStoreExpirationAfterAnchor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceVectorStoreExpirationAfterAnchor([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004178`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceVectorStoreFileAttributes(
    Nullable<GatewayInferenceVectorStoreFileAttributesValueValue>,
);
impl GatewayInferenceVectorStoreFileAttributes {
    pub fn new(value: Nullable<GatewayInferenceVectorStoreFileAttributesValueValue>) -> Self {
        Self(value)
    }
    pub fn as_inner(&self) -> &Nullable<GatewayInferenceVectorStoreFileAttributesValueValue> {
        &self.0
    }
    pub fn into_inner(self) -> Nullable<GatewayInferenceVectorStoreFileAttributesValueValue> {
        self.0
    }
}
impl fmt::Debug for GatewayInferenceVectorStoreFileAttributes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceVectorStoreFileAttributes([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004180`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceVectorStoreFileAttributesValueValue {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceVectorStoreFileAttributesValueValue {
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
impl GatewayInferenceVectorStoreFileAttributesValueValue {
    pub fn builder() -> GatewayInferenceVectorStoreFileAttributesValueValueBuilder {
        GatewayInferenceVectorStoreFileAttributesValueValueBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004180";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceVectorStoreFileAttributesValueValueBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceVectorStoreFileAttributesValueValueBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceVectorStoreFileAttributesValueValue> {
        Ok(GatewayInferenceVectorStoreFileAttributesValueValue {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceVectorStoreFileAttributesValueValue> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceVectorStoreFileAttributesValueValue::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceVectorStoreFileAttributesValueValueBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceVectorStoreFileAttributesValueValueBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceVectorStoreFileAttributesValueValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceVectorStoreFileAttributesValueValue([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005571`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceVectorStoreFileBatchObject {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "object")]
    pub object: GatewayInferenceVectorStoreFileBatchObjectObject,
    #[serde(rename = "created_at")]
    pub created_at: FiniteNumber,
    #[serde(rename = "vector_store_id")]
    pub vector_store_id: String,
    #[serde(rename = "status")]
    pub status: GatewayInferenceVectorStoreFileBatchObjectStatus,
    #[serde(rename = "file_counts")]
    pub file_counts: GatewayInferenceVectorStoreFileBatchObjectFileCounts,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceVectorStoreFileBatchObject {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "object",
            "created_at",
            "vector_store_id",
            "status",
            "file_counts",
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
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("object", &self.object)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("vector_store_id", &self.vector_store_id)?;
        map.serialize_entry("status", &self.status)?;
        map.serialize_entry("file_counts", &self.file_counts)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceVectorStoreFileBatchObject {
    pub fn builder() -> GatewayInferenceVectorStoreFileBatchObjectBuilder {
        GatewayInferenceVectorStoreFileBatchObjectBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005571";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceVectorStoreFileBatchObjectBuilder {
    id: Option<String>,
    object: Option<GatewayInferenceVectorStoreFileBatchObjectObject>,
    created_at: Option<FiniteNumber>,
    vector_store_id: Option<String>,
    status: Option<GatewayInferenceVectorStoreFileBatchObjectStatus>,
    file_counts: Option<GatewayInferenceVectorStoreFileBatchObjectFileCounts>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceVectorStoreFileBatchObjectBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn object(mut self, value: GatewayInferenceVectorStoreFileBatchObjectObject) -> Self {
        self.object = Some(value);
        self
    }
    pub fn created_at(mut self, value: FiniteNumber) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn vector_store_id(mut self, value: String) -> Self {
        self.vector_store_id = Some(value);
        self
    }
    pub fn status(mut self, value: GatewayInferenceVectorStoreFileBatchObjectStatus) -> Self {
        self.status = Some(value);
        self
    }
    pub fn file_counts(
        mut self,
        value: GatewayInferenceVectorStoreFileBatchObjectFileCounts,
    ) -> Self {
        self.file_counts = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceVectorStoreFileBatchObject> {
        Ok(GatewayInferenceVectorStoreFileBatchObject {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            vector_store_id: self
                .vector_store_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            file_counts: self
                .file_counts
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceVectorStoreFileBatchObject> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceVectorStoreFileBatchObject::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceVectorStoreFileBatchObjectBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceVectorStoreFileBatchObjectBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceVectorStoreFileBatchObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceVectorStoreFileBatchObject([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005585`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceVectorStoreFileBatchObjectFileCounts {
    #[serde(rename = "in_progress")]
    pub in_progress: FiniteNumber,
    #[serde(rename = "completed")]
    pub completed: FiniteNumber,
    #[serde(rename = "failed")]
    pub failed: FiniteNumber,
    #[serde(rename = "cancelled")]
    pub cancelled: FiniteNumber,
    #[serde(rename = "total")]
    pub total: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceVectorStoreFileBatchObjectFileCounts {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["in_progress", "completed", "failed", "cancelled", "total"];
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
        map.serialize_entry("in_progress", &self.in_progress)?;
        map.serialize_entry("completed", &self.completed)?;
        map.serialize_entry("failed", &self.failed)?;
        map.serialize_entry("cancelled", &self.cancelled)?;
        map.serialize_entry("total", &self.total)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceVectorStoreFileBatchObjectFileCounts {
    pub fn builder() -> GatewayInferenceVectorStoreFileBatchObjectFileCountsBuilder {
        GatewayInferenceVectorStoreFileBatchObjectFileCountsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005585";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceVectorStoreFileBatchObjectFileCountsBuilder {
    in_progress: Option<FiniteNumber>,
    completed: Option<FiniteNumber>,
    failed: Option<FiniteNumber>,
    cancelled: Option<FiniteNumber>,
    total: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceVectorStoreFileBatchObjectFileCountsBuilder {
    pub fn in_progress(mut self, value: FiniteNumber) -> Self {
        self.in_progress = Some(value);
        self
    }
    pub fn completed(mut self, value: FiniteNumber) -> Self {
        self.completed = Some(value);
        self
    }
    pub fn failed(mut self, value: FiniteNumber) -> Self {
        self.failed = Some(value);
        self
    }
    pub fn cancelled(mut self, value: FiniteNumber) -> Self {
        self.cancelled = Some(value);
        self
    }
    pub fn total(mut self, value: FiniteNumber) -> Self {
        self.total = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceVectorStoreFileBatchObjectFileCounts> {
        Ok(GatewayInferenceVectorStoreFileBatchObjectFileCounts {
            in_progress: self
                .in_progress
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            completed: self
                .completed
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            failed: self
                .failed
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            cancelled: self
                .cancelled
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total: self
                .total
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceVectorStoreFileBatchObjectFileCounts> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceVectorStoreFileBatchObjectFileCounts::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceVectorStoreFileBatchObjectFileCountsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceVectorStoreFileBatchObjectFileCountsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceVectorStoreFileBatchObjectFileCounts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceVectorStoreFileBatchObjectFileCounts([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005575`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceVectorStoreFileBatchObjectObject {
    VectorStoreFilesBatch,
    VectorStoreFileBatch,
    Unknown(String),
}
impl GatewayInferenceVectorStoreFileBatchObjectObject {
    pub fn as_str(&self) -> &str {
        match self {
            Self::VectorStoreFilesBatch => "vector_store.files_batch",
            Self::VectorStoreFileBatch => "vector_store.file_batch",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceVectorStoreFileBatchObjectObject {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceVectorStoreFileBatchObjectObject {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "vector_store.files_batch" => Self::VectorStoreFilesBatch,
            "vector_store.file_batch" => Self::VectorStoreFileBatch,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceVectorStoreFileBatchObjectObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceVectorStoreFileBatchObjectObject([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005580`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceVectorStoreFileBatchObjectStatus {
    InProgress,
    Completed,
    Cancelled,
    Failed,
    Unknown(String),
}
impl GatewayInferenceVectorStoreFileBatchObjectStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::InProgress => "in_progress",
            Self::Completed => "completed",
            Self::Cancelled => "cancelled",
            Self::Failed => "failed",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceVectorStoreFileBatchObjectStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceVectorStoreFileBatchObjectStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "in_progress" => Self::InProgress,
            "completed" => Self::Completed,
            "cancelled" => Self::Cancelled,
            "failed" => Self::Failed,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceVectorStoreFileBatchObjectStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceVectorStoreFileBatchObjectStatus([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005508`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceVectorStoreFileObject {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "object")]
    pub object: GatewayInferenceVectorStoreFileObjectObject,
    #[serde(rename = "usage_bytes")]
    pub usage_bytes: FiniteNumber,
    #[serde(rename = "created_at")]
    pub created_at: FiniteNumber,
    #[serde(rename = "vector_store_id")]
    pub vector_store_id: String,
    #[serde(rename = "status")]
    pub status: GatewayInferenceVectorStoreFileObjectStatus,
    #[serde(rename = "last_error")]
    pub last_error: Nullable<GatewayInferenceVectorStoreFileObjectLastError>,
    #[serde(rename = "chunking_strategy", default)]
    pub chunking_strategy: Optional<GatewayInferenceVectorStoreFileObjectChunkingStrategy>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceVectorStoreFileObject {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "object",
            "usage_bytes",
            "created_at",
            "vector_store_id",
            "status",
            "last_error",
            "chunking_strategy",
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
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("object", &self.object)?;
        map.serialize_entry("usage_bytes", &self.usage_bytes)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("vector_store_id", &self.vector_store_id)?;
        map.serialize_entry("status", &self.status)?;
        map.serialize_entry("last_error", &self.last_error)?;
        if !self.chunking_strategy.is_unset() {
            map.serialize_entry("chunking_strategy", &self.chunking_strategy)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceVectorStoreFileObject {
    pub fn builder() -> GatewayInferenceVectorStoreFileObjectBuilder {
        GatewayInferenceVectorStoreFileObjectBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005508";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceVectorStoreFileObjectBuilder {
    id: Option<String>,
    object: Option<GatewayInferenceVectorStoreFileObjectObject>,
    usage_bytes: Option<FiniteNumber>,
    created_at: Option<FiniteNumber>,
    vector_store_id: Option<String>,
    status: Option<GatewayInferenceVectorStoreFileObjectStatus>,
    last_error: Option<Nullable<GatewayInferenceVectorStoreFileObjectLastError>>,
    chunking_strategy: Optional<GatewayInferenceVectorStoreFileObjectChunkingStrategy>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceVectorStoreFileObjectBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn object(mut self, value: GatewayInferenceVectorStoreFileObjectObject) -> Self {
        self.object = Some(value);
        self
    }
    pub fn usage_bytes(mut self, value: FiniteNumber) -> Self {
        self.usage_bytes = Some(value);
        self
    }
    pub fn created_at(mut self, value: FiniteNumber) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn vector_store_id(mut self, value: String) -> Self {
        self.vector_store_id = Some(value);
        self
    }
    pub fn status(mut self, value: GatewayInferenceVectorStoreFileObjectStatus) -> Self {
        self.status = Some(value);
        self
    }
    pub fn last_error(
        mut self,
        value: Nullable<GatewayInferenceVectorStoreFileObjectLastError>,
    ) -> Self {
        self.last_error = Some(value);
        self
    }
    pub fn chunking_strategy(
        mut self,
        value: Optional<GatewayInferenceVectorStoreFileObjectChunkingStrategy>,
    ) -> Self {
        self.chunking_strategy = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceVectorStoreFileObject> {
        Ok(GatewayInferenceVectorStoreFileObject {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            usage_bytes: self
                .usage_bytes
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            vector_store_id: self
                .vector_store_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            last_error: self
                .last_error
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            chunking_strategy: self.chunking_strategy,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceVectorStoreFileObject> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceVectorStoreFileObject::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceVectorStoreFileObjectBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceVectorStoreFileObjectBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceVectorStoreFileObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceVectorStoreFileObject([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005531`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceVectorStoreFileObjectChunkingStrategy {
    Variant1(GatewayInferenceStaticChunkingStrategyResponseParam),
    Variant2(GatewayInferenceOtherChunkingStrategyResponseParam),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceVectorStoreFileObjectChunkingStrategy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceVectorStoreFileObjectChunkingStrategy([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005522`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceVectorStoreFileObjectLastError {
    #[serde(rename = "code")]
    pub code: GatewayInferenceVectorStoreFileObjectLastErrorCode,
    #[serde(rename = "message")]
    pub message: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceVectorStoreFileObjectLastError {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["code", "message"];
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
        map.serialize_entry("code", &self.code)?;
        map.serialize_entry("message", &self.message)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceVectorStoreFileObjectLastError {
    pub fn builder() -> GatewayInferenceVectorStoreFileObjectLastErrorBuilder {
        GatewayInferenceVectorStoreFileObjectLastErrorBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005522";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceVectorStoreFileObjectLastErrorBuilder {
    code: Option<GatewayInferenceVectorStoreFileObjectLastErrorCode>,
    message: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceVectorStoreFileObjectLastErrorBuilder {
    pub fn code(mut self, value: GatewayInferenceVectorStoreFileObjectLastErrorCode) -> Self {
        self.code = Some(value);
        self
    }
    pub fn message(mut self, value: String) -> Self {
        self.message = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceVectorStoreFileObjectLastError> {
        Ok(GatewayInferenceVectorStoreFileObjectLastError {
            code: self
                .code
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            message: self
                .message
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceVectorStoreFileObjectLastError> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceVectorStoreFileObjectLastError::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceVectorStoreFileObjectLastErrorBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceVectorStoreFileObjectLastErrorBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceVectorStoreFileObjectLastError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceVectorStoreFileObjectLastError([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005524`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceVectorStoreFileObjectLastErrorCode {
    InternalError,
    FileNotFound,
    ParsingError,
    UnhandledMimeType,
    Unknown(String),
}
impl GatewayInferenceVectorStoreFileObjectLastErrorCode {
    pub fn as_str(&self) -> &str {
        match self {
            Self::InternalError => "internal_error",
            Self::FileNotFound => "file_not_found",
            Self::ParsingError => "parsing_error",
            Self::UnhandledMimeType => "unhandled_mime_type",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceVectorStoreFileObjectLastErrorCode {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceVectorStoreFileObjectLastErrorCode {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "internal_error" => Self::InternalError,
            "file_not_found" => Self::FileNotFound,
            "parsing_error" => Self::ParsingError,
            "unhandled_mime_type" => Self::UnhandledMimeType,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceVectorStoreFileObjectLastErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceVectorStoreFileObjectLastErrorCode([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005512`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceVectorStoreFileObjectObject {
    VectorStoreFile,
}
impl GatewayInferenceVectorStoreFileObjectObject {
    pub fn as_str(&self) -> &str {
        match self {
            Self::VectorStoreFile => "vector_store.file",
        }
    }
}
impl Serialize for GatewayInferenceVectorStoreFileObjectObject {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceVectorStoreFileObjectObject {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "vector_store.file" => Ok(Self::VectorStoreFile),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceVectorStoreFileObjectObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceVectorStoreFileObjectObject([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005516`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceVectorStoreFileObjectStatus {
    InProgress,
    Completed,
    Cancelled,
    Failed,
    Unknown(String),
}
impl GatewayInferenceVectorStoreFileObjectStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::InProgress => "in_progress",
            Self::Completed => "completed",
            Self::Cancelled => "cancelled",
            Self::Failed => "failed",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceVectorStoreFileObjectStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceVectorStoreFileObjectStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "in_progress" => Self::InProgress,
            "completed" => Self::Completed,
            "cancelled" => Self::Cancelled,
            "failed" => Self::Failed,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceVectorStoreFileObjectStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceVectorStoreFileObjectStatus([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005395`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceVectorStoreObject {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "object")]
    pub object: GatewayInferenceVectorStoreObjectObject,
    #[serde(rename = "created_at")]
    pub created_at: FiniteNumber,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "usage_bytes")]
    pub usage_bytes: FiniteNumber,
    #[serde(rename = "file_counts")]
    pub file_counts: GatewayInferenceVectorStoreObjectFileCounts,
    #[serde(rename = "status")]
    pub status: GatewayInferenceVectorStoreObjectStatus,
    #[serde(rename = "expires_after", default)]
    pub expires_after: Optional<GatewayInferenceVectorStoreExpirationAfter>,
    #[serde(rename = "expires_at", default)]
    pub expires_at: Patch<FiniteNumber>,
    #[serde(rename = "last_active_at")]
    pub last_active_at: Nullable<FiniteNumber>,
    #[serde(rename = "metadata")]
    pub metadata: Nullable<GatewayInferenceVectorStoreObjectMetadata>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceVectorStoreObject {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "object",
            "created_at",
            "name",
            "usage_bytes",
            "file_counts",
            "status",
            "expires_after",
            "expires_at",
            "last_active_at",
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
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("object", &self.object)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("usage_bytes", &self.usage_bytes)?;
        map.serialize_entry("file_counts", &self.file_counts)?;
        map.serialize_entry("status", &self.status)?;
        if !self.expires_after.is_unset() {
            map.serialize_entry("expires_after", &self.expires_after)?;
        }
        if !self.expires_at.is_unset() {
            map.serialize_entry("expires_at", &self.expires_at)?;
        }
        map.serialize_entry("last_active_at", &self.last_active_at)?;
        map.serialize_entry("metadata", &self.metadata)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceVectorStoreObject {
    pub fn builder() -> GatewayInferenceVectorStoreObjectBuilder {
        GatewayInferenceVectorStoreObjectBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005395";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceVectorStoreObjectBuilder {
    id: Option<String>,
    object: Option<GatewayInferenceVectorStoreObjectObject>,
    created_at: Option<FiniteNumber>,
    name: Option<String>,
    usage_bytes: Option<FiniteNumber>,
    file_counts: Option<GatewayInferenceVectorStoreObjectFileCounts>,
    status: Option<GatewayInferenceVectorStoreObjectStatus>,
    expires_after: Optional<GatewayInferenceVectorStoreExpirationAfter>,
    expires_at: Patch<FiniteNumber>,
    last_active_at: Option<Nullable<FiniteNumber>>,
    metadata: Option<Nullable<GatewayInferenceVectorStoreObjectMetadata>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceVectorStoreObjectBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn object(mut self, value: GatewayInferenceVectorStoreObjectObject) -> Self {
        self.object = Some(value);
        self
    }
    pub fn created_at(mut self, value: FiniteNumber) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn usage_bytes(mut self, value: FiniteNumber) -> Self {
        self.usage_bytes = Some(value);
        self
    }
    pub fn file_counts(mut self, value: GatewayInferenceVectorStoreObjectFileCounts) -> Self {
        self.file_counts = Some(value);
        self
    }
    pub fn status(mut self, value: GatewayInferenceVectorStoreObjectStatus) -> Self {
        self.status = Some(value);
        self
    }
    pub fn expires_after(
        mut self,
        value: Optional<GatewayInferenceVectorStoreExpirationAfter>,
    ) -> Self {
        self.expires_after = value;
        self
    }
    pub fn expires_at(mut self, value: Patch<FiniteNumber>) -> Self {
        self.expires_at = value;
        self
    }
    pub fn last_active_at(mut self, value: Nullable<FiniteNumber>) -> Self {
        self.last_active_at = Some(value);
        self
    }
    pub fn metadata(mut self, value: Nullable<GatewayInferenceVectorStoreObjectMetadata>) -> Self {
        self.metadata = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceVectorStoreObject> {
        Ok(GatewayInferenceVectorStoreObject {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            usage_bytes: self
                .usage_bytes
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            file_counts: self
                .file_counts
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            expires_after: self.expires_after,
            expires_at: self.expires_at,
            last_active_at: self
                .last_active_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            metadata: self
                .metadata
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceVectorStoreObject> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceVectorStoreObject::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceVectorStoreObjectBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceVectorStoreObjectBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceVectorStoreObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceVectorStoreObject([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005403`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceVectorStoreObjectFileCounts {
    #[serde(rename = "in_progress")]
    pub in_progress: FiniteNumber,
    #[serde(rename = "completed")]
    pub completed: FiniteNumber,
    #[serde(rename = "failed")]
    pub failed: FiniteNumber,
    #[serde(rename = "cancelled")]
    pub cancelled: FiniteNumber,
    #[serde(rename = "total")]
    pub total: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceVectorStoreObjectFileCounts {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["in_progress", "completed", "failed", "cancelled", "total"];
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
        map.serialize_entry("in_progress", &self.in_progress)?;
        map.serialize_entry("completed", &self.completed)?;
        map.serialize_entry("failed", &self.failed)?;
        map.serialize_entry("cancelled", &self.cancelled)?;
        map.serialize_entry("total", &self.total)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceVectorStoreObjectFileCounts {
    pub fn builder() -> GatewayInferenceVectorStoreObjectFileCountsBuilder {
        GatewayInferenceVectorStoreObjectFileCountsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005403";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceVectorStoreObjectFileCountsBuilder {
    in_progress: Option<FiniteNumber>,
    completed: Option<FiniteNumber>,
    failed: Option<FiniteNumber>,
    cancelled: Option<FiniteNumber>,
    total: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceVectorStoreObjectFileCountsBuilder {
    pub fn in_progress(mut self, value: FiniteNumber) -> Self {
        self.in_progress = Some(value);
        self
    }
    pub fn completed(mut self, value: FiniteNumber) -> Self {
        self.completed = Some(value);
        self
    }
    pub fn failed(mut self, value: FiniteNumber) -> Self {
        self.failed = Some(value);
        self
    }
    pub fn cancelled(mut self, value: FiniteNumber) -> Self {
        self.cancelled = Some(value);
        self
    }
    pub fn total(mut self, value: FiniteNumber) -> Self {
        self.total = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceVectorStoreObjectFileCounts> {
        Ok(GatewayInferenceVectorStoreObjectFileCounts {
            in_progress: self
                .in_progress
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            completed: self
                .completed
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            failed: self
                .failed
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            cancelled: self
                .cancelled
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total: self
                .total
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceVectorStoreObjectFileCounts> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceVectorStoreObjectFileCounts::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceVectorStoreObjectFileCountsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceVectorStoreObjectFileCountsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceVectorStoreObjectFileCounts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceVectorStoreObjectFileCounts([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005426`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceVectorStoreObjectMetadata {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceVectorStoreObjectMetadata {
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
impl GatewayInferenceVectorStoreObjectMetadata {
    pub fn builder() -> GatewayInferenceVectorStoreObjectMetadataBuilder {
        GatewayInferenceVectorStoreObjectMetadataBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005426";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceVectorStoreObjectMetadataBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceVectorStoreObjectMetadataBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceVectorStoreObjectMetadata> {
        Ok(GatewayInferenceVectorStoreObjectMetadata {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceVectorStoreObjectMetadata> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceVectorStoreObjectMetadata::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceVectorStoreObjectMetadataBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceVectorStoreObjectMetadataBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceVectorStoreObjectMetadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceVectorStoreObjectMetadata([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005399`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceVectorStoreObjectObject {
    VectorStore,
}
impl GatewayInferenceVectorStoreObjectObject {
    pub fn as_str(&self) -> &str {
        match self {
            Self::VectorStore => "vector_store",
        }
    }
}
impl Serialize for GatewayInferenceVectorStoreObjectObject {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceVectorStoreObjectObject {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "vector_store" => Ok(Self::VectorStore),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceVectorStoreObjectObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceVectorStoreObjectObject([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005410`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceVectorStoreObjectStatus {
    Expired,
    InProgress,
    Completed,
    Unknown(String),
}
impl GatewayInferenceVectorStoreObjectStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Expired => "expired",
            Self::InProgress => "in_progress",
            Self::Completed => "completed",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceVectorStoreObjectStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceVectorStoreObjectStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "expired" => Self::Expired,
            "in_progress" => Self::InProgress,
            "completed" => Self::Completed,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceVectorStoreObjectStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceVectorStoreObjectStatus([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004273`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceWait {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceWaitType,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceWait {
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
impl GatewayInferenceWait {
    pub fn builder() -> GatewayInferenceWaitBuilder {
        GatewayInferenceWaitBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004273";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceWaitBuilder {
    r#type: Option<GatewayInferenceWaitType>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceWaitBuilder {
    pub fn r#type(mut self, value: GatewayInferenceWaitType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceWait> {
        Ok(GatewayInferenceWait {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceWait> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceWait::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceWaitBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceWaitBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceWait {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceWait([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004276`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceWaitType {
    Wait,
}
impl GatewayInferenceWaitType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Wait => "wait",
        }
    }
}
impl Serialize for GatewayInferenceWaitType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceWaitType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "wait" => Ok(Self::Wait),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceWaitType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceWaitType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004034`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceWebSearchContextSize {
    Low,
    Medium,
    High,
    Unknown(String),
}
impl GatewayInferenceWebSearchContextSize {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceWebSearchContextSize {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceWebSearchContextSize {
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
impl fmt::Debug for GatewayInferenceWebSearchContextSize {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceWebSearchContextSize([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004014`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceWebSearchTool {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceWebSearchToolType,
    #[serde(rename = "user_location", default)]
    pub user_location: Patch<GatewayInferenceWebSearchToolUserLocation>,
    #[serde(rename = "search_context_size", default)]
    pub search_context_size: Optional<GatewayInferenceWebSearchContextSize>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceWebSearchTool {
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
impl GatewayInferenceWebSearchTool {
    pub fn builder() -> GatewayInferenceWebSearchToolBuilder {
        GatewayInferenceWebSearchToolBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004014";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceWebSearchToolBuilder {
    r#type: Option<GatewayInferenceWebSearchToolType>,
    user_location: Patch<GatewayInferenceWebSearchToolUserLocation>,
    search_context_size: Optional<GatewayInferenceWebSearchContextSize>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceWebSearchToolBuilder {
    pub fn r#type(mut self, value: GatewayInferenceWebSearchToolType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn user_location(
        mut self,
        value: Patch<GatewayInferenceWebSearchToolUserLocation>,
    ) -> Self {
        self.user_location = value;
        self
    }
    pub fn search_context_size(
        mut self,
        value: Optional<GatewayInferenceWebSearchContextSize>,
    ) -> Self {
        self.search_context_size = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceWebSearchTool> {
        Ok(GatewayInferenceWebSearchTool {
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
    ) -> crate::Result<GatewayInferenceWebSearchTool> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceWebSearchTool::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceWebSearchToolBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceWebSearchToolBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceWebSearchTool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceWebSearchTool([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004198`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceWebSearchToolCall {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceWebSearchToolCallType,
    #[serde(rename = "status")]
    pub status: GatewayInferenceWebSearchToolCallStatus,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceWebSearchToolCall {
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
impl GatewayInferenceWebSearchToolCall {
    pub fn builder() -> GatewayInferenceWebSearchToolCallBuilder {
        GatewayInferenceWebSearchToolCallBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004198";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceWebSearchToolCallBuilder {
    id: Option<String>,
    r#type: Option<GatewayInferenceWebSearchToolCallType>,
    status: Option<GatewayInferenceWebSearchToolCallStatus>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceWebSearchToolCallBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn r#type(mut self, value: GatewayInferenceWebSearchToolCallType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn status(mut self, value: GatewayInferenceWebSearchToolCallStatus) -> Self {
        self.status = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceWebSearchToolCall> {
        Ok(GatewayInferenceWebSearchToolCall {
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
    ) -> crate::Result<GatewayInferenceWebSearchToolCall> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceWebSearchToolCall::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceWebSearchToolCallBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceWebSearchToolCallBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceWebSearchToolCall {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceWebSearchToolCall([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004203`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceWebSearchToolCallStatus {
    InProgress,
    Searching,
    Completed,
    Failed,
    Unknown(String),
}
impl GatewayInferenceWebSearchToolCallStatus {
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
impl Serialize for GatewayInferenceWebSearchToolCallStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceWebSearchToolCallStatus {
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
impl fmt::Debug for GatewayInferenceWebSearchToolCallStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceWebSearchToolCallStatus([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004202`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceWebSearchToolCallType {
    WebSearchCall,
}
impl GatewayInferenceWebSearchToolCallType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::WebSearchCall => "web_search_call",
        }
    }
}
impl Serialize for GatewayInferenceWebSearchToolCallType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceWebSearchToolCallType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "web_search_call" => Ok(Self::WebSearchCall),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceWebSearchToolCallType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceWebSearchToolCallType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004017`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceWebSearchToolType {
    WebSearchPreview,
    WebSearchPreview20250311,
    Unknown(String),
}
impl GatewayInferenceWebSearchToolType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::WebSearchPreview => "web_search_preview",
            Self::WebSearchPreview20250311 => "web_search_preview_2025_03_11",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceWebSearchToolType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceWebSearchToolType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "web_search_preview" => Self::WebSearchPreview,
            "web_search_preview_2025_03_11" => Self::WebSearchPreview20250311,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceWebSearchToolType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceWebSearchToolType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004022`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceWebSearchToolUserLocation {
    #[serde(rename = "country", default)]
    pub country: Optional<String>,
    #[serde(rename = "region", default)]
    pub region: Optional<String>,
    #[serde(rename = "city", default)]
    pub city: Optional<String>,
    #[serde(rename = "timezone", default)]
    pub timezone: Optional<String>,
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceWebSearchToolUserLocationType,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceWebSearchToolUserLocation {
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
impl GatewayInferenceWebSearchToolUserLocation {
    pub fn builder() -> GatewayInferenceWebSearchToolUserLocationBuilder {
        GatewayInferenceWebSearchToolUserLocationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004022";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceWebSearchToolUserLocationBuilder {
    country: Optional<String>,
    region: Optional<String>,
    city: Optional<String>,
    timezone: Optional<String>,
    r#type: Option<GatewayInferenceWebSearchToolUserLocationType>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceWebSearchToolUserLocationBuilder {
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
    pub fn r#type(mut self, value: GatewayInferenceWebSearchToolUserLocationType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceWebSearchToolUserLocation> {
        Ok(GatewayInferenceWebSearchToolUserLocation {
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
    ) -> crate::Result<GatewayInferenceWebSearchToolUserLocation> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceWebSearchToolUserLocation::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceWebSearchToolUserLocationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceWebSearchToolUserLocationBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceWebSearchToolUserLocation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceWebSearchToolUserLocation([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004032`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceWebSearchToolUserLocationType {
    Approximate,
}
impl GatewayInferenceWebSearchToolUserLocationType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Approximate => "approximate",
        }
    }
}
impl Serialize for GatewayInferenceWebSearchToolUserLocationType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceWebSearchToolUserLocationType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "approximate" => Ok(Self::Approximate),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceWebSearchToolUserLocationType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceWebSearchToolUserLocationType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007274`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayIntegration {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "organisation_id", default)]
    pub organisation_id: Optional<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "owner_id")]
    pub owner_id: String,
    #[serde(rename = "status")]
    pub status: String,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "last_updated_at")]
    pub last_updated_at: Nullable<String>,
    #[serde(rename = "slug")]
    pub slug: String,
    #[serde(rename = "tags", default)]
    pub tags: Patch<JsonValue>,
    #[serde(rename = "description")]
    pub description: Nullable<String>,
    #[serde(rename = "workspaces_count", default)]
    pub workspaces_count: Optional<FiniteNumber>,
    #[serde(rename = "type", default)]
    pub r#type: Optional<String>,
    #[serde(rename = "workspace_id")]
    pub workspace_id: Nullable<String>,
    #[serde(rename = "ai_provider_id")]
    pub ai_provider_id: String,
    #[serde(rename = "object")]
    pub object: String,
    #[serde(rename = "masked_key", default)]
    pub masked_key: Patch<String>,
    #[serde(rename = "configurations", default)]
    pub configurations: Patch<GatewayIntegrationConfigurations>,
    #[serde(rename = "global_workspace_access_settings", default)]
    pub global_workspace_access_settings: Patch<GatewayGlobalWorkspaceAccess>,
    #[serde(rename = "allow_all_models", default)]
    pub allow_all_models: Optional<bool>,
    #[serde(rename = "workspace_count", default)]
    pub workspace_count: Optional<FiniteNumber>,
    #[serde(rename = "secret_mappings", default)]
    pub secret_mappings: Patch<Vec<GatewayCatalogSecretMapping>>,
    #[serde(rename = "pricing_adjustments", default)]
    pub pricing_adjustments: Patch<GatewayIntegrationPricingAdjustments>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayIntegration {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "organisation_id",
            "name",
            "owner_id",
            "status",
            "created_at",
            "last_updated_at",
            "slug",
            "tags",
            "description",
            "workspaces_count",
            "type",
            "workspace_id",
            "ai_provider_id",
            "object",
            "masked_key",
            "configurations",
            "global_workspace_access_settings",
            "allow_all_models",
            "workspace_count",
            "secret_mappings",
            "pricing_adjustments",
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
        map.serialize_entry("id", &self.id)?;
        if !self.organisation_id.is_unset() {
            map.serialize_entry("organisation_id", &self.organisation_id)?;
        }
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("owner_id", &self.owner_id)?;
        map.serialize_entry("status", &self.status)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("last_updated_at", &self.last_updated_at)?;
        map.serialize_entry("slug", &self.slug)?;
        if !self.tags.is_unset() {
            map.serialize_entry("tags", &self.tags)?;
        }
        map.serialize_entry("description", &self.description)?;
        if !self.workspaces_count.is_unset() {
            map.serialize_entry("workspaces_count", &self.workspaces_count)?;
        }
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        map.serialize_entry("workspace_id", &self.workspace_id)?;
        map.serialize_entry("ai_provider_id", &self.ai_provider_id)?;
        map.serialize_entry("object", &self.object)?;
        if !self.masked_key.is_unset() {
            map.serialize_entry("masked_key", &self.masked_key)?;
        }
        if !self.configurations.is_unset() {
            map.serialize_entry("configurations", &self.configurations)?;
        }
        if !self.global_workspace_access_settings.is_unset() {
            map.serialize_entry(
                "global_workspace_access_settings",
                &self.global_workspace_access_settings,
            )?;
        }
        if !self.allow_all_models.is_unset() {
            map.serialize_entry("allow_all_models", &self.allow_all_models)?;
        }
        if !self.workspace_count.is_unset() {
            map.serialize_entry("workspace_count", &self.workspace_count)?;
        }
        if !self.secret_mappings.is_unset() {
            map.serialize_entry("secret_mappings", &self.secret_mappings)?;
        }
        if !self.pricing_adjustments.is_unset() {
            map.serialize_entry("pricing_adjustments", &self.pricing_adjustments)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayIntegration {
    pub fn builder() -> GatewayIntegrationBuilder {
        GatewayIntegrationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007274";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayIntegrationBuilder {
    id: Option<String>,
    organisation_id: Optional<String>,
    name: Option<String>,
    owner_id: Option<String>,
    status: Option<String>,
    created_at: Option<String>,
    last_updated_at: Option<Nullable<String>>,
    slug: Option<String>,
    tags: Patch<JsonValue>,
    description: Option<Nullable<String>>,
    workspaces_count: Optional<FiniteNumber>,
    r#type: Optional<String>,
    workspace_id: Option<Nullable<String>>,
    ai_provider_id: Option<String>,
    object: Option<String>,
    masked_key: Patch<String>,
    configurations: Patch<GatewayIntegrationConfigurations>,
    global_workspace_access_settings: Patch<GatewayGlobalWorkspaceAccess>,
    allow_all_models: Optional<bool>,
    workspace_count: Optional<FiniteNumber>,
    secret_mappings: Patch<Vec<GatewayCatalogSecretMapping>>,
    pricing_adjustments: Patch<GatewayIntegrationPricingAdjustments>,
    extensions: Extensions<JsonValue>,
}
impl GatewayIntegrationBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn organisation_id(mut self, value: Optional<String>) -> Self {
        self.organisation_id = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn owner_id(mut self, value: String) -> Self {
        self.owner_id = Some(value);
        self
    }
    pub fn status(mut self, value: String) -> Self {
        self.status = Some(value);
        self
    }
    pub fn created_at(mut self, value: String) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn last_updated_at(mut self, value: Nullable<String>) -> Self {
        self.last_updated_at = Some(value);
        self
    }
    pub fn slug(mut self, value: String) -> Self {
        self.slug = Some(value);
        self
    }
    pub fn tags(mut self, value: Patch<JsonValue>) -> Self {
        self.tags = value;
        self
    }
    pub fn description(mut self, value: Nullable<String>) -> Self {
        self.description = Some(value);
        self
    }
    pub fn workspaces_count(mut self, value: Optional<FiniteNumber>) -> Self {
        self.workspaces_count = value;
        self
    }
    pub fn r#type(mut self, value: Optional<String>) -> Self {
        self.r#type = value;
        self
    }
    pub fn workspace_id(mut self, value: Nullable<String>) -> Self {
        self.workspace_id = Some(value);
        self
    }
    pub fn ai_provider_id(mut self, value: String) -> Self {
        self.ai_provider_id = Some(value);
        self
    }
    pub fn object(mut self, value: String) -> Self {
        self.object = Some(value);
        self
    }
    pub fn masked_key(mut self, value: Patch<String>) -> Self {
        self.masked_key = value;
        self
    }
    pub fn configurations(mut self, value: Patch<GatewayIntegrationConfigurations>) -> Self {
        self.configurations = value;
        self
    }
    pub fn global_workspace_access_settings(
        mut self,
        value: Patch<GatewayGlobalWorkspaceAccess>,
    ) -> Self {
        self.global_workspace_access_settings = value;
        self
    }
    pub fn allow_all_models(mut self, value: Optional<bool>) -> Self {
        self.allow_all_models = value;
        self
    }
    pub fn workspace_count(mut self, value: Optional<FiniteNumber>) -> Self {
        self.workspace_count = value;
        self
    }
    pub fn secret_mappings(mut self, value: Patch<Vec<GatewayCatalogSecretMapping>>) -> Self {
        self.secret_mappings = value;
        self
    }
    pub fn pricing_adjustments(
        mut self,
        value: Patch<GatewayIntegrationPricingAdjustments>,
    ) -> Self {
        self.pricing_adjustments = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayIntegration> {
        Ok(GatewayIntegration {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            organisation_id: self.organisation_id,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            owner_id: self
                .owner_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            last_updated_at: self
                .last_updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            slug: self
                .slug
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tags: self.tags,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            workspaces_count: self.workspaces_count,
            r#type: self.r#type,
            workspace_id: self
                .workspace_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            ai_provider_id: self
                .ai_provider_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            masked_key: self.masked_key,
            configurations: self.configurations,
            global_workspace_access_settings: self.global_workspace_access_settings,
            allow_all_models: self.allow_all_models,
            workspace_count: self.workspace_count,
            secret_mappings: self.secret_mappings,
            pricing_adjustments: self.pricing_adjustments,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayIntegration> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayIntegration::parse(value, mode)
    }
}
impl fmt::Debug for GatewayIntegrationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayIntegrationBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayIntegration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayIntegration([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayIntegrationConfiguration {
    Variant1(GatewayOpenAIConfiguration),
    Variant2(GatewayAzureOpenAIConfiguration),
    Variant3(GatewayBedrockConfiguration),
    Variant4(GatewaySageMakerConfiguration),
    Variant5(GatewayVertexAIConfiguration),
    Variant6(GatewayAzureAIConfiguration),
    Variant7(GatewayWorkersAIConfiguration),
    Variant8(GatewayHuggingFaceConfiguration),
    Variant9(GatewayCortexConfiguration),
    Variant10(GatewayCustomHostConfiguration),
    Variant11(GatewayJsonObject),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayIntegrationConfiguration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayIntegrationConfiguration([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007303`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayIntegrationConfigurations {
    Variant1(GatewayCatalogProviderConfiguration),
    Variant2(String),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayIntegrationConfigurations {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayIntegrationConfigurations([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006351`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct GatewayIntegrationCreateRequest {
    pub organisation_id: String,
    pub workspace_id: Optional<String>,
    pub ai_provider_id: String,
    pub name: String,
    pub slug: String,
    pub description: Optional<String>,
    pub configurations: Optional<GatewayIntegrationCreateRequestConfigurations>,
    pub key: Optional<String>,
    pub secret_mappings: Optional<Vec<GatewaySecretMapping>>,
    pub create_default_provider: Optional<bool>,
    pub default_provider_slug: Optional<String>,
    pub pricing_adjustments: Patch<GatewayIntegrationCreateRequestPricingAdjustments>,
    pub tags: Patch<TypedMap<String>>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for GatewayIntegrationCreateRequest {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut tags: Patch<TypedMap<String>> = Default::default();
        if let Some(value) = raw.remove("tags") {
            match crate::json_decode::from_value::<Patch<TypedMap<String>>>(value.clone()) {
                Ok(value) => tags = value,
                Err(_) => {
                    raw.insert("tags".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "organisation_id")]
            organisation_id: String,
            #[serde(rename = "workspace_id", default)]
            workspace_id: Optional<String>,
            #[serde(rename = "ai_provider_id")]
            ai_provider_id: String,
            #[serde(rename = "name")]
            name: String,
            #[serde(rename = "slug")]
            slug: String,
            #[serde(rename = "description", default)]
            description: Optional<String>,
            #[serde(rename = "configurations", default)]
            configurations: Optional<GatewayIntegrationCreateRequestConfigurations>,
            #[serde(rename = "key", default)]
            key: Optional<String>,
            #[serde(rename = "secret_mappings", default)]
            secret_mappings: Optional<Vec<GatewaySecretMapping>>,
            #[serde(rename = "create_default_provider", default)]
            create_default_provider: Optional<bool>,
            #[serde(rename = "default_provider_slug", default)]
            default_provider_slug: Optional<String>,
            #[serde(rename = "pricing_adjustments", default)]
            pricing_adjustments: Patch<GatewayIntegrationCreateRequestPricingAdjustments>,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            organisation_id: baseline.organisation_id,
            workspace_id: baseline.workspace_id,
            ai_provider_id: baseline.ai_provider_id,
            name: baseline.name,
            slug: baseline.slug,
            description: baseline.description,
            configurations: baseline.configurations,
            key: baseline.key,
            secret_mappings: baseline.secret_mappings,
            create_default_provider: baseline.create_default_provider,
            default_provider_slug: baseline.default_provider_slug,
            pricing_adjustments: baseline.pricing_adjustments,
            tags,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for GatewayIntegrationCreateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "organisation_id",
            "workspace_id",
            "ai_provider_id",
            "name",
            "slug",
            "description",
            "configurations",
            "key",
            "secret_mappings",
            "create_default_provider",
            "default_provider_slug",
            "pricing_adjustments",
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
        map.serialize_entry("organisation_id", &self.organisation_id)?;
        if !self.workspace_id.is_unset() {
            map.serialize_entry("workspace_id", &self.workspace_id)?;
        }
        map.serialize_entry("ai_provider_id", &self.ai_provider_id)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("slug", &self.slug)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.configurations.is_unset() {
            map.serialize_entry("configurations", &self.configurations)?;
        }
        if !self.key.is_unset() {
            map.serialize_entry("key", &self.key)?;
        }
        if !self.secret_mappings.is_unset() {
            map.serialize_entry("secret_mappings", &self.secret_mappings)?;
        }
        if !self.create_default_provider.is_unset() {
            map.serialize_entry("create_default_provider", &self.create_default_provider)?;
        }
        if !self.default_provider_slug.is_unset() {
            map.serialize_entry("default_provider_slug", &self.default_provider_slug)?;
        }
        if !self.pricing_adjustments.is_unset() {
            map.serialize_entry("pricing_adjustments", &self.pricing_adjustments)?;
        }
        if !self.tags.is_unset() {
            map.serialize_entry("tags", &self.tags)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "tags" && !self.tags.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayIntegrationCreateRequest {
    pub fn builder() -> GatewayIntegrationCreateRequestBuilder {
        GatewayIntegrationCreateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_adopt2612_s006351";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayIntegrationCreateRequestBuilder {
    organisation_id: Option<String>,
    workspace_id: Optional<String>,
    ai_provider_id: Option<String>,
    name: Option<String>,
    slug: Option<String>,
    description: Optional<String>,
    configurations: Optional<GatewayIntegrationCreateRequestConfigurations>,
    key: Optional<String>,
    secret_mappings: Optional<Vec<GatewaySecretMapping>>,
    create_default_provider: Optional<bool>,
    default_provider_slug: Optional<String>,
    pricing_adjustments: Patch<GatewayIntegrationCreateRequestPricingAdjustments>,
    tags: Patch<TypedMap<String>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayIntegrationCreateRequestBuilder {
    pub fn organisation_id(mut self, value: String) -> Self {
        self.organisation_id = Some(value);
        self
    }
    pub fn workspace_id(mut self, value: Optional<String>) -> Self {
        self.workspace_id = value;
        self
    }
    pub fn ai_provider_id(mut self, value: String) -> Self {
        self.ai_provider_id = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn slug(mut self, value: String) -> Self {
        self.slug = Some(value);
        self
    }
    pub fn description(mut self, value: Optional<String>) -> Self {
        self.description = value;
        self
    }
    pub fn configurations(
        mut self,
        value: Optional<GatewayIntegrationCreateRequestConfigurations>,
    ) -> Self {
        self.configurations = value;
        self
    }
    pub fn key(mut self, value: Optional<String>) -> Self {
        self.key = value;
        self
    }
    pub fn secret_mappings(mut self, value: Optional<Vec<GatewaySecretMapping>>) -> Self {
        self.secret_mappings = value;
        self
    }
    pub fn create_default_provider(mut self, value: Optional<bool>) -> Self {
        self.create_default_provider = value;
        self
    }
    pub fn default_provider_slug(mut self, value: Optional<String>) -> Self {
        self.default_provider_slug = value;
        self
    }
    pub fn pricing_adjustments(
        mut self,
        value: Patch<GatewayIntegrationCreateRequestPricingAdjustments>,
    ) -> Self {
        self.pricing_adjustments = value;
        self
    }
    pub fn tags(mut self, value: Patch<TypedMap<String>>) -> Self {
        self.tags = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayIntegrationCreateRequest> {
        Ok(GatewayIntegrationCreateRequest {
            organisation_id: self
                .organisation_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            workspace_id: self.workspace_id,
            ai_provider_id: self
                .ai_provider_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            slug: self
                .slug
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            configurations: self.configurations,
            key: self.key,
            secret_mappings: self.secret_mappings,
            create_default_provider: self.create_default_provider,
            default_provider_slug: self.default_provider_slug,
            pricing_adjustments: self.pricing_adjustments,
            tags: self.tags,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayIntegrationCreateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayIntegrationCreateRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayIntegrationCreateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayIntegrationCreateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayIntegrationCreateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayIntegrationCreateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006357`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayIntegrationCreateRequestConfigurations(
    Intersection<GatewayCatalogProviderConfiguration, GatewayJsonObject>,
);
impl GatewayIntegrationCreateRequestConfigurations {
    pub fn new(
        left: GatewayCatalogProviderConfiguration,
        right: GatewayJsonObject,
    ) -> crate::Result<Self> {
        Intersection::new(left, right).map(Self)
    }
    pub fn left(&self) -> &GatewayCatalogProviderConfiguration {
        self.0.left()
    }
    pub fn right(&self) -> &GatewayJsonObject {
        self.0.right()
    }
}
impl fmt::Debug for GatewayIntegrationCreateRequestConfigurations {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayIntegrationCreateRequestConfigurations([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002066`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayIntegrationCreateRequestPricingAdjustments {
    #[serde(rename = "multiplier", default)]
    pub multiplier: Optional<GatewayRequestPricingMultiplier>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayIntegrationCreateRequestPricingAdjustments {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["multiplier"];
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
        if !self.multiplier.is_unset() {
            map.serialize_entry("multiplier", &self.multiplier)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayIntegrationCreateRequestPricingAdjustments {
    pub fn builder() -> GatewayIntegrationCreateRequestPricingAdjustmentsBuilder {
        GatewayIntegrationCreateRequestPricingAdjustmentsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002066";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayIntegrationCreateRequestPricingAdjustmentsBuilder {
    multiplier: Optional<GatewayRequestPricingMultiplier>,
    extensions: Extensions<JsonValue>,
}
impl GatewayIntegrationCreateRequestPricingAdjustmentsBuilder {
    pub fn multiplier(mut self, value: Optional<GatewayRequestPricingMultiplier>) -> Self {
        self.multiplier = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayIntegrationCreateRequestPricingAdjustments> {
        Ok(GatewayIntegrationCreateRequestPricingAdjustments {
            multiplier: self.multiplier,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayIntegrationCreateRequestPricingAdjustments> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayIntegrationCreateRequestPricingAdjustments::parse(value, mode)
    }
}
impl fmt::Debug for GatewayIntegrationCreateRequestPricingAdjustmentsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayIntegrationCreateRequestPricingAdjustmentsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayIntegrationCreateRequestPricingAdjustments {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayIntegrationCreateRequestPricingAdjustments([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006379`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayIntegrationModelUpdate {
    #[serde(rename = "slug")]
    pub slug: String,
    #[serde(rename = "enabled")]
    pub enabled: bool,
    #[serde(rename = "is_custom", default)]
    pub is_custom: Patch<bool>,
    #[serde(rename = "is_finetune", default)]
    pub is_finetune: Patch<bool>,
    #[serde(rename = "base_model_slug", default)]
    pub base_model_slug: Patch<String>,
    #[serde(rename = "configurations", default)]
    pub configurations: Optional<GatewayIntegrationModelUpdateConfigurations>,
    #[serde(rename = "pricing_config", default)]
    pub pricing_config: Optional<GatewayIntegrationModelUpdatePricingConfig>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayIntegrationModelUpdate {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "slug",
            "enabled",
            "is_custom",
            "is_finetune",
            "base_model_slug",
            "configurations",
            "pricing_config",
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
        map.serialize_entry("slug", &self.slug)?;
        map.serialize_entry("enabled", &self.enabled)?;
        if !self.is_custom.is_unset() {
            map.serialize_entry("is_custom", &self.is_custom)?;
        }
        if !self.is_finetune.is_unset() {
            map.serialize_entry("is_finetune", &self.is_finetune)?;
        }
        if !self.base_model_slug.is_unset() {
            map.serialize_entry("base_model_slug", &self.base_model_slug)?;
        }
        if !self.configurations.is_unset() {
            map.serialize_entry("configurations", &self.configurations)?;
        }
        if !self.pricing_config.is_unset() {
            map.serialize_entry("pricing_config", &self.pricing_config)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayIntegrationModelUpdate {
    pub fn builder() -> GatewayIntegrationModelUpdateBuilder {
        GatewayIntegrationModelUpdateBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006379";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayIntegrationModelUpdateBuilder {
    slug: Option<String>,
    enabled: Option<bool>,
    is_custom: Patch<bool>,
    is_finetune: Patch<bool>,
    base_model_slug: Patch<String>,
    configurations: Optional<GatewayIntegrationModelUpdateConfigurations>,
    pricing_config: Optional<GatewayIntegrationModelUpdatePricingConfig>,
    extensions: Extensions<JsonValue>,
}
impl GatewayIntegrationModelUpdateBuilder {
    pub fn slug(mut self, value: String) -> Self {
        self.slug = Some(value);
        self
    }
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }
    pub fn is_custom(mut self, value: Patch<bool>) -> Self {
        self.is_custom = value;
        self
    }
    pub fn is_finetune(mut self, value: Patch<bool>) -> Self {
        self.is_finetune = value;
        self
    }
    pub fn base_model_slug(mut self, value: Patch<String>) -> Self {
        self.base_model_slug = value;
        self
    }
    pub fn configurations(
        mut self,
        value: Optional<GatewayIntegrationModelUpdateConfigurations>,
    ) -> Self {
        self.configurations = value;
        self
    }
    pub fn pricing_config(
        mut self,
        value: Optional<GatewayIntegrationModelUpdatePricingConfig>,
    ) -> Self {
        self.pricing_config = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayIntegrationModelUpdate> {
        Ok(GatewayIntegrationModelUpdate {
            slug: self
                .slug
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            enabled: self
                .enabled
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            is_custom: self.is_custom,
            is_finetune: self.is_finetune,
            base_model_slug: self.base_model_slug,
            configurations: self.configurations,
            pricing_config: self.pricing_config,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayIntegrationModelUpdate> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayIntegrationModelUpdate::parse(value, mode)
    }
}
impl fmt::Debug for GatewayIntegrationModelUpdateBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayIntegrationModelUpdateBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayIntegrationModelUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayIntegrationModelUpdate([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006391`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayIntegrationModelUpdateConfigurations(
    Intersection<GatewayIntegrationModelUpdateConfigurationsLeft, GatewayJsonObject>,
);
impl GatewayIntegrationModelUpdateConfigurations {
    pub fn new(
        left: GatewayIntegrationModelUpdateConfigurationsLeft,
        right: GatewayJsonObject,
    ) -> crate::Result<Self> {
        Intersection::new(left, right).map(Self)
    }
    pub fn left(&self) -> &GatewayIntegrationModelUpdateConfigurationsLeft {
        self.0.left()
    }
    pub fn right(&self) -> &GatewayJsonObject {
        self.0.right()
    }
}
impl fmt::Debug for GatewayIntegrationModelUpdateConfigurations {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayIntegrationModelUpdateConfigurations([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006392`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayIntegrationModelUpdateConfigurationsLeft {
    #[serde(rename = "custom_host", default)]
    pub custom_host: Optional<String>,
    #[serde(rename = "custom_headers", default)]
    pub custom_headers: Optional<GatewayIntegrationModelUpdateConfigurationsLeftCustomHeaders>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayIntegrationModelUpdateConfigurationsLeft {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["custom_host", "custom_headers"];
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
        if !self.custom_host.is_unset() {
            map.serialize_entry("custom_host", &self.custom_host)?;
        }
        if !self.custom_headers.is_unset() {
            map.serialize_entry("custom_headers", &self.custom_headers)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayIntegrationModelUpdateConfigurationsLeft {
    pub fn builder() -> GatewayIntegrationModelUpdateConfigurationsLeftBuilder {
        GatewayIntegrationModelUpdateConfigurationsLeftBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006392";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayIntegrationModelUpdateConfigurationsLeftBuilder {
    custom_host: Optional<String>,
    custom_headers: Optional<GatewayIntegrationModelUpdateConfigurationsLeftCustomHeaders>,
    extensions: Extensions<JsonValue>,
}
impl GatewayIntegrationModelUpdateConfigurationsLeftBuilder {
    pub fn custom_host(mut self, value: Optional<String>) -> Self {
        self.custom_host = value;
        self
    }
    pub fn custom_headers(
        mut self,
        value: Optional<GatewayIntegrationModelUpdateConfigurationsLeftCustomHeaders>,
    ) -> Self {
        self.custom_headers = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayIntegrationModelUpdateConfigurationsLeft> {
        Ok(GatewayIntegrationModelUpdateConfigurationsLeft {
            custom_host: self.custom_host,
            custom_headers: self.custom_headers,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayIntegrationModelUpdateConfigurationsLeft> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayIntegrationModelUpdateConfigurationsLeft::parse(value, mode)
    }
}
impl fmt::Debug for GatewayIntegrationModelUpdateConfigurationsLeftBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayIntegrationModelUpdateConfigurationsLeftBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayIntegrationModelUpdateConfigurationsLeft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayIntegrationModelUpdateConfigurationsLeft([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006396`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayIntegrationModelUpdateConfigurationsLeftCustomHeaders {
    #[serde(rename = "key", default)]
    pub key: Optional<String>,
    #[serde(rename = "value", default)]
    pub value: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<OpenValue<String>>,
}
impl Serialize for GatewayIntegrationModelUpdateConfigurationsLeftCustomHeaders {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["key", "value"];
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
        if !self.key.is_unset() {
            map.serialize_entry("key", &self.key)?;
        }
        if !self.value.is_unset() {
            map.serialize_entry("value", &self.value)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayIntegrationModelUpdateConfigurationsLeftCustomHeaders {
    pub fn builder() -> GatewayIntegrationModelUpdateConfigurationsLeftCustomHeadersBuilder {
        GatewayIntegrationModelUpdateConfigurationsLeftCustomHeadersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006396";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayIntegrationModelUpdateConfigurationsLeftCustomHeadersBuilder {
    key: Optional<String>,
    value: Optional<String>,
    extensions: Extensions<OpenValue<String>>,
}
impl GatewayIntegrationModelUpdateConfigurationsLeftCustomHeadersBuilder {
    pub fn key(mut self, value: Optional<String>) -> Self {
        self.key = value;
        self
    }
    pub fn value(mut self, value: Optional<String>) -> Self {
        self.value = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: OpenValue<String>) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayIntegrationModelUpdateConfigurationsLeftCustomHeaders> {
        Ok(
            GatewayIntegrationModelUpdateConfigurationsLeftCustomHeaders {
                key: self.key,
                value: self.value,
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayIntegrationModelUpdateConfigurationsLeftCustomHeaders> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayIntegrationModelUpdateConfigurationsLeftCustomHeaders::parse(value, mode)
    }
}
impl fmt::Debug for GatewayIntegrationModelUpdateConfigurationsLeftCustomHeadersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayIntegrationModelUpdateConfigurationsLeftCustomHeadersBuilder([REDACTED])",
        )
    }
}
impl fmt::Debug for GatewayIntegrationModelUpdateConfigurationsLeftCustomHeaders {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayIntegrationModelUpdateConfigurationsLeftCustomHeaders([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006403`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayIntegrationModelUpdatePricingConfig(
    Intersection<GatewayPricingConfigRequest, GatewayJsonObject>,
);
impl GatewayIntegrationModelUpdatePricingConfig {
    pub fn new(left: GatewayPricingConfigRequest, right: GatewayJsonObject) -> crate::Result<Self> {
        Intersection::new(left, right).map(Self)
    }
    pub fn left(&self) -> &GatewayPricingConfigRequest {
        self.0.left()
    }
    pub fn right(&self) -> &GatewayJsonObject {
        self.0.right()
    }
}
impl fmt::Debug for GatewayIntegrationModelUpdatePricingConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayIntegrationModelUpdatePricingConfig([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006404`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayIntegrationModelsBulkUpdateRequest {
    #[serde(rename = "models")]
    pub models: Vec<GatewayIntegrationModelUpdate>,
    #[serde(rename = "allow_all_models", default)]
    pub allow_all_models: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayIntegrationModelsBulkUpdateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["models", "allow_all_models"];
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
        map.serialize_entry("models", &self.models)?;
        if !self.allow_all_models.is_unset() {
            map.serialize_entry("allow_all_models", &self.allow_all_models)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayIntegrationModelsBulkUpdateRequest {
    pub fn builder() -> GatewayIntegrationModelsBulkUpdateRequestBuilder {
        GatewayIntegrationModelsBulkUpdateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006404";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayIntegrationModelsBulkUpdateRequestBuilder {
    models: Option<Vec<GatewayIntegrationModelUpdate>>,
    allow_all_models: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayIntegrationModelsBulkUpdateRequestBuilder {
    pub fn models(mut self, value: Vec<GatewayIntegrationModelUpdate>) -> Self {
        self.models = Some(value);
        self
    }
    pub fn allow_all_models(mut self, value: Optional<bool>) -> Self {
        self.allow_all_models = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayIntegrationModelsBulkUpdateRequest> {
        Ok(GatewayIntegrationModelsBulkUpdateRequest {
            models: self
                .models
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            allow_all_models: self.allow_all_models,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayIntegrationModelsBulkUpdateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayIntegrationModelsBulkUpdateRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayIntegrationModelsBulkUpdateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayIntegrationModelsBulkUpdateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayIntegrationModelsBulkUpdateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayIntegrationModelsBulkUpdateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007363`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayIntegrationModelsResponse {
    #[serde(rename = "models")]
    pub models: Vec<GatewayIntegrationModelsResponseModelsItem>,
    #[serde(rename = "total", default)]
    pub total: Optional<FiniteNumber>,
    #[serde(rename = "allow_all_models")]
    pub allow_all_models: bool,
    #[serde(rename = "object")]
    pub object: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayIntegrationModelsResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["models", "total", "allow_all_models", "object"];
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
        map.serialize_entry("models", &self.models)?;
        if !self.total.is_unset() {
            map.serialize_entry("total", &self.total)?;
        }
        map.serialize_entry("allow_all_models", &self.allow_all_models)?;
        map.serialize_entry("object", &self.object)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayIntegrationModelsResponse {
    pub fn builder() -> GatewayIntegrationModelsResponseBuilder {
        GatewayIntegrationModelsResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007363";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayIntegrationModelsResponseBuilder {
    models: Option<Vec<GatewayIntegrationModelsResponseModelsItem>>,
    total: Optional<FiniteNumber>,
    allow_all_models: Option<bool>,
    object: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayIntegrationModelsResponseBuilder {
    pub fn models(mut self, value: Vec<GatewayIntegrationModelsResponseModelsItem>) -> Self {
        self.models = Some(value);
        self
    }
    pub fn total(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total = value;
        self
    }
    pub fn allow_all_models(mut self, value: bool) -> Self {
        self.allow_all_models = Some(value);
        self
    }
    pub fn object(mut self, value: String) -> Self {
        self.object = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayIntegrationModelsResponse> {
        Ok(GatewayIntegrationModelsResponse {
            models: self
                .models
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total: self.total,
            allow_all_models: self
                .allow_all_models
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
    ) -> crate::Result<GatewayIntegrationModelsResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayIntegrationModelsResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayIntegrationModelsResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayIntegrationModelsResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayIntegrationModelsResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayIntegrationModelsResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007366`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayIntegrationModelsResponseModelsItem {
    #[serde(rename = "slug")]
    pub slug: String,
    #[serde(rename = "enabled")]
    pub enabled: bool,
    #[serde(rename = "name", default)]
    pub name: Optional<String>,
    #[serde(rename = "is_custom", default)]
    pub is_custom: Patch<GatewayIntegrationModelsResponseModelsItemIsCustom>,
    #[serde(rename = "is_finetune", default)]
    pub is_finetune: Patch<GatewayIntegrationModelsResponseModelsItemIsFinetune>,
    #[serde(rename = "base_model_slug", default)]
    pub base_model_slug: Patch<String>,
    #[serde(rename = "pricing_config", default)]
    pub pricing_config: Patch<GatewayPricingConfig>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayIntegrationModelsResponseModelsItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "slug",
            "enabled",
            "name",
            "is_custom",
            "is_finetune",
            "base_model_slug",
            "pricing_config",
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
        map.serialize_entry("slug", &self.slug)?;
        map.serialize_entry("enabled", &self.enabled)?;
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.is_custom.is_unset() {
            map.serialize_entry("is_custom", &self.is_custom)?;
        }
        if !self.is_finetune.is_unset() {
            map.serialize_entry("is_finetune", &self.is_finetune)?;
        }
        if !self.base_model_slug.is_unset() {
            map.serialize_entry("base_model_slug", &self.base_model_slug)?;
        }
        if !self.pricing_config.is_unset() {
            map.serialize_entry("pricing_config", &self.pricing_config)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayIntegrationModelsResponseModelsItem {
    pub fn builder() -> GatewayIntegrationModelsResponseModelsItemBuilder {
        GatewayIntegrationModelsResponseModelsItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007366";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayIntegrationModelsResponseModelsItemBuilder {
    slug: Option<String>,
    enabled: Option<bool>,
    name: Optional<String>,
    is_custom: Patch<GatewayIntegrationModelsResponseModelsItemIsCustom>,
    is_finetune: Patch<GatewayIntegrationModelsResponseModelsItemIsFinetune>,
    base_model_slug: Patch<String>,
    pricing_config: Patch<GatewayPricingConfig>,
    extensions: Extensions<JsonValue>,
}
impl GatewayIntegrationModelsResponseModelsItemBuilder {
    pub fn slug(mut self, value: String) -> Self {
        self.slug = Some(value);
        self
    }
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }
    pub fn name(mut self, value: Optional<String>) -> Self {
        self.name = value;
        self
    }
    pub fn is_custom(
        mut self,
        value: Patch<GatewayIntegrationModelsResponseModelsItemIsCustom>,
    ) -> Self {
        self.is_custom = value;
        self
    }
    pub fn is_finetune(
        mut self,
        value: Patch<GatewayIntegrationModelsResponseModelsItemIsFinetune>,
    ) -> Self {
        self.is_finetune = value;
        self
    }
    pub fn base_model_slug(mut self, value: Patch<String>) -> Self {
        self.base_model_slug = value;
        self
    }
    pub fn pricing_config(mut self, value: Patch<GatewayPricingConfig>) -> Self {
        self.pricing_config = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayIntegrationModelsResponseModelsItem> {
        Ok(GatewayIntegrationModelsResponseModelsItem {
            slug: self
                .slug
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            enabled: self
                .enabled
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self.name,
            is_custom: self.is_custom,
            is_finetune: self.is_finetune,
            base_model_slug: self.base_model_slug,
            pricing_config: self.pricing_config,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayIntegrationModelsResponseModelsItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayIntegrationModelsResponseModelsItem::parse(value, mode)
    }
}
impl fmt::Debug for GatewayIntegrationModelsResponseModelsItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayIntegrationModelsResponseModelsItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayIntegrationModelsResponseModelsItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayIntegrationModelsResponseModelsItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007374`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayIntegrationModelsResponseModelsItemIsCustom {
    Variant1(bool),
    Variant2(GatewayIntegrationModelsResponseModelsItemIsCustomVariant2),
    Variant3(GatewayIntegrationModelsResponseModelsItemIsCustomVariant3),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayIntegrationModelsResponseModelsItemIsCustom {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayIntegrationModelsResponseModelsItemIsCustom([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007376`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize)]
#[serde(transparent)]
pub struct GatewayIntegrationModelsResponseModelsItemIsCustomVariant2(FiniteNumber);
impl GatewayIntegrationModelsResponseModelsItemIsCustomVariant2 {
    pub fn new(value: FiniteNumber) -> crate::Result<Self> {
        if value.as_f64() == Some(0.0) {
            Ok(Self(value))
        } else {
            Err(crate::Error::new(crate::ErrorKind::Validation))
        }
    }
    pub fn as_inner(&self) -> &FiniteNumber {
        &self.0
    }
    pub fn into_inner(self) -> FiniteNumber {
        self.0
    }
}
impl<'de> Deserialize<'de> for GatewayIntegrationModelsResponseModelsItemIsCustomVariant2 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = FiniteNumber::deserialize(d)?;
        Self::new(value).map_err(|_| serde::de::Error::custom("literal value mismatch"))
    }
}
impl fmt::Debug for GatewayIntegrationModelsResponseModelsItemIsCustomVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayIntegrationModelsResponseModelsItemIsCustomVariant2([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007377`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize)]
#[serde(transparent)]
pub struct GatewayIntegrationModelsResponseModelsItemIsCustomVariant3(FiniteNumber);
impl GatewayIntegrationModelsResponseModelsItemIsCustomVariant3 {
    pub fn new(value: FiniteNumber) -> crate::Result<Self> {
        if value.as_f64() == Some(1.0) {
            Ok(Self(value))
        } else {
            Err(crate::Error::new(crate::ErrorKind::Validation))
        }
    }
    pub fn as_inner(&self) -> &FiniteNumber {
        &self.0
    }
    pub fn into_inner(self) -> FiniteNumber {
        self.0
    }
}
impl<'de> Deserialize<'de> for GatewayIntegrationModelsResponseModelsItemIsCustomVariant3 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = FiniteNumber::deserialize(d)?;
        Self::new(value).map_err(|_| serde::de::Error::custom("literal value mismatch"))
    }
}
impl fmt::Debug for GatewayIntegrationModelsResponseModelsItemIsCustomVariant3 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayIntegrationModelsResponseModelsItemIsCustomVariant3([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007380`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayIntegrationModelsResponseModelsItemIsFinetune {
    Variant1(bool),
    Variant2(GatewayIntegrationModelsResponseModelsItemIsFinetuneVariant2),
    Variant3(GatewayIntegrationModelsResponseModelsItemIsFinetuneVariant3),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayIntegrationModelsResponseModelsItemIsFinetune {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayIntegrationModelsResponseModelsItemIsFinetune([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007382`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize)]
#[serde(transparent)]
pub struct GatewayIntegrationModelsResponseModelsItemIsFinetuneVariant2(FiniteNumber);
impl GatewayIntegrationModelsResponseModelsItemIsFinetuneVariant2 {
    pub fn new(value: FiniteNumber) -> crate::Result<Self> {
        if value.as_f64() == Some(0.0) {
            Ok(Self(value))
        } else {
            Err(crate::Error::new(crate::ErrorKind::Validation))
        }
    }
    pub fn as_inner(&self) -> &FiniteNumber {
        &self.0
    }
    pub fn into_inner(self) -> FiniteNumber {
        self.0
    }
}
impl<'de> Deserialize<'de> for GatewayIntegrationModelsResponseModelsItemIsFinetuneVariant2 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = FiniteNumber::deserialize(d)?;
        Self::new(value).map_err(|_| serde::de::Error::custom("literal value mismatch"))
    }
}
impl fmt::Debug for GatewayIntegrationModelsResponseModelsItemIsFinetuneVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayIntegrationModelsResponseModelsItemIsFinetuneVariant2([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007383`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize)]
#[serde(transparent)]
pub struct GatewayIntegrationModelsResponseModelsItemIsFinetuneVariant3(FiniteNumber);
impl GatewayIntegrationModelsResponseModelsItemIsFinetuneVariant3 {
    pub fn new(value: FiniteNumber) -> crate::Result<Self> {
        if value.as_f64() == Some(1.0) {
            Ok(Self(value))
        } else {
            Err(crate::Error::new(crate::ErrorKind::Validation))
        }
    }
    pub fn as_inner(&self) -> &FiniteNumber {
        &self.0
    }
    pub fn into_inner(self) -> FiniteNumber {
        self.0
    }
}
impl<'de> Deserialize<'de> for GatewayIntegrationModelsResponseModelsItemIsFinetuneVariant3 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = FiniteNumber::deserialize(d)?;
        Self::new(value).map_err(|_| serde::de::Error::custom("literal value mismatch"))
    }
}
impl fmt::Debug for GatewayIntegrationModelsResponseModelsItemIsFinetuneVariant3 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayIntegrationModelsResponseModelsItemIsFinetuneVariant3([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001965`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayIntegrationPricingAdjustments {
    #[serde(rename = "multiplier", default)]
    pub multiplier: Optional<GatewayPricingMultiplier>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayIntegrationPricingAdjustments {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["multiplier"];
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
        if !self.multiplier.is_unset() {
            map.serialize_entry("multiplier", &self.multiplier)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayIntegrationPricingAdjustments {
    pub fn builder() -> GatewayIntegrationPricingAdjustmentsBuilder {
        GatewayIntegrationPricingAdjustmentsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001965";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayIntegrationPricingAdjustmentsBuilder {
    multiplier: Optional<GatewayPricingMultiplier>,
    extensions: Extensions<JsonValue>,
}
impl GatewayIntegrationPricingAdjustmentsBuilder {
    pub fn multiplier(mut self, value: Optional<GatewayPricingMultiplier>) -> Self {
        self.multiplier = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayIntegrationPricingAdjustments> {
        Ok(GatewayIntegrationPricingAdjustments {
            multiplier: self.multiplier,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayIntegrationPricingAdjustments> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayIntegrationPricingAdjustments::parse(value, mode)
    }
}
impl fmt::Debug for GatewayIntegrationPricingAdjustmentsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayIntegrationPricingAdjustmentsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayIntegrationPricingAdjustments {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayIntegrationPricingAdjustments([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006366`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct GatewayIntegrationUpdateRequest {
    pub name: Optional<String>,
    pub description: Optional<String>,
    pub configurations: Optional<GatewayIntegrationUpdateRequestConfigurations>,
    pub key: Optional<String>,
    pub secret_mappings: Optional<Vec<GatewaySecretMapping>>,
    pub pricing_adjustments: Patch<GatewayIntegrationCreateRequestPricingAdjustments>,
    pub tags: Patch<TypedMap<String>>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for GatewayIntegrationUpdateRequest {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut tags: Patch<TypedMap<String>> = Default::default();
        if let Some(value) = raw.remove("tags") {
            match crate::json_decode::from_value::<Patch<TypedMap<String>>>(value.clone()) {
                Ok(value) => tags = value,
                Err(_) => {
                    raw.insert("tags".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "name", default)]
            name: Optional<String>,
            #[serde(rename = "description", default)]
            description: Optional<String>,
            #[serde(rename = "configurations", default)]
            configurations: Optional<GatewayIntegrationUpdateRequestConfigurations>,
            #[serde(rename = "key", default)]
            key: Optional<String>,
            #[serde(rename = "secret_mappings", default)]
            secret_mappings: Optional<Vec<GatewaySecretMapping>>,
            #[serde(rename = "pricing_adjustments", default)]
            pricing_adjustments: Patch<GatewayIntegrationCreateRequestPricingAdjustments>,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            name: baseline.name,
            description: baseline.description,
            configurations: baseline.configurations,
            key: baseline.key,
            secret_mappings: baseline.secret_mappings,
            pricing_adjustments: baseline.pricing_adjustments,
            tags,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for GatewayIntegrationUpdateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "name",
            "description",
            "configurations",
            "key",
            "secret_mappings",
            "pricing_adjustments",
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
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.configurations.is_unset() {
            map.serialize_entry("configurations", &self.configurations)?;
        }
        if !self.key.is_unset() {
            map.serialize_entry("key", &self.key)?;
        }
        if !self.secret_mappings.is_unset() {
            map.serialize_entry("secret_mappings", &self.secret_mappings)?;
        }
        if !self.pricing_adjustments.is_unset() {
            map.serialize_entry("pricing_adjustments", &self.pricing_adjustments)?;
        }
        if !self.tags.is_unset() {
            map.serialize_entry("tags", &self.tags)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "tags" && !self.tags.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayIntegrationUpdateRequest {
    pub fn builder() -> GatewayIntegrationUpdateRequestBuilder {
        GatewayIntegrationUpdateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_adopt2612_s006366";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayIntegrationUpdateRequestBuilder {
    name: Optional<String>,
    description: Optional<String>,
    configurations: Optional<GatewayIntegrationUpdateRequestConfigurations>,
    key: Optional<String>,
    secret_mappings: Optional<Vec<GatewaySecretMapping>>,
    pricing_adjustments: Patch<GatewayIntegrationCreateRequestPricingAdjustments>,
    tags: Patch<TypedMap<String>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayIntegrationUpdateRequestBuilder {
    pub fn name(mut self, value: Optional<String>) -> Self {
        self.name = value;
        self
    }
    pub fn description(mut self, value: Optional<String>) -> Self {
        self.description = value;
        self
    }
    pub fn configurations(
        mut self,
        value: Optional<GatewayIntegrationUpdateRequestConfigurations>,
    ) -> Self {
        self.configurations = value;
        self
    }
    pub fn key(mut self, value: Optional<String>) -> Self {
        self.key = value;
        self
    }
    pub fn secret_mappings(mut self, value: Optional<Vec<GatewaySecretMapping>>) -> Self {
        self.secret_mappings = value;
        self
    }
    pub fn pricing_adjustments(
        mut self,
        value: Patch<GatewayIntegrationCreateRequestPricingAdjustments>,
    ) -> Self {
        self.pricing_adjustments = value;
        self
    }
    pub fn tags(mut self, value: Patch<TypedMap<String>>) -> Self {
        self.tags = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayIntegrationUpdateRequest> {
        Ok(GatewayIntegrationUpdateRequest {
            name: self.name,
            description: self.description,
            configurations: self.configurations,
            key: self.key,
            secret_mappings: self.secret_mappings,
            pricing_adjustments: self.pricing_adjustments,
            tags: self.tags,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayIntegrationUpdateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayIntegrationUpdateRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayIntegrationUpdateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayIntegrationUpdateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayIntegrationUpdateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayIntegrationUpdateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006373`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayIntegrationUpdateRequestConfigurations(
    Intersection<GatewayCatalogProviderConfiguration, GatewayJsonObject>,
);
impl GatewayIntegrationUpdateRequestConfigurations {
    pub fn new(
        left: GatewayCatalogProviderConfiguration,
        right: GatewayJsonObject,
    ) -> crate::Result<Self> {
        Intersection::new(left, right).map(Self)
    }
    pub fn left(&self) -> &GatewayCatalogProviderConfiguration {
        self.0.left()
    }
    pub fn right(&self) -> &GatewayJsonObject {
        self.0.right()
    }
}
impl fmt::Debug for GatewayIntegrationUpdateRequestConfigurations {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayIntegrationUpdateRequestConfigurations([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007393`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayIntegrationWorkspace {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "usage_limits")]
    pub usage_limits: Nullable<GatewayIntegrationWorkspaceUsageLimits>,
    #[serde(rename = "rate_limits")]
    pub rate_limits: Nullable<GatewayIntegrationWorkspaceRateLimits>,
    #[serde(rename = "enabled")]
    pub enabled: bool,
    #[serde(rename = "status")]
    pub status: String,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "last_updated_at")]
    pub last_updated_at: Nullable<String>,
    #[serde(rename = "last_reset_at")]
    pub last_reset_at: Nullable<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayIntegrationWorkspace {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "usage_limits",
            "rate_limits",
            "enabled",
            "status",
            "created_at",
            "last_updated_at",
            "last_reset_at",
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
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("usage_limits", &self.usage_limits)?;
        map.serialize_entry("rate_limits", &self.rate_limits)?;
        map.serialize_entry("enabled", &self.enabled)?;
        map.serialize_entry("status", &self.status)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("last_updated_at", &self.last_updated_at)?;
        map.serialize_entry("last_reset_at", &self.last_reset_at)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayIntegrationWorkspace {
    pub fn builder() -> GatewayIntegrationWorkspaceBuilder {
        GatewayIntegrationWorkspaceBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007393";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayIntegrationWorkspaceBuilder {
    id: Option<String>,
    usage_limits: Option<Nullable<GatewayIntegrationWorkspaceUsageLimits>>,
    rate_limits: Option<Nullable<GatewayIntegrationWorkspaceRateLimits>>,
    enabled: Option<bool>,
    status: Option<String>,
    created_at: Option<String>,
    last_updated_at: Option<Nullable<String>>,
    last_reset_at: Option<Nullable<String>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayIntegrationWorkspaceBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn usage_limits(mut self, value: Nullable<GatewayIntegrationWorkspaceUsageLimits>) -> Self {
        self.usage_limits = Some(value);
        self
    }
    pub fn rate_limits(mut self, value: Nullable<GatewayIntegrationWorkspaceRateLimits>) -> Self {
        self.rate_limits = Some(value);
        self
    }
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }
    pub fn status(mut self, value: String) -> Self {
        self.status = Some(value);
        self
    }
    pub fn created_at(mut self, value: String) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn last_updated_at(mut self, value: Nullable<String>) -> Self {
        self.last_updated_at = Some(value);
        self
    }
    pub fn last_reset_at(mut self, value: Nullable<String>) -> Self {
        self.last_reset_at = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayIntegrationWorkspace> {
        Ok(GatewayIntegrationWorkspace {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            usage_limits: self
                .usage_limits
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rate_limits: self
                .rate_limits
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            enabled: self
                .enabled
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            last_updated_at: self
                .last_updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            last_reset_at: self
                .last_reset_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayIntegrationWorkspace> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayIntegrationWorkspace::parse(value, mode)
    }
}
impl fmt::Debug for GatewayIntegrationWorkspaceBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayIntegrationWorkspaceBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayIntegrationWorkspace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayIntegrationWorkspace([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007403`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayIntegrationWorkspaceRateLimits {
    Variant1(Vec<GatewayRateLimit>),
    Variant2(TypedMap<JsonValue>),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayIntegrationWorkspaceRateLimits {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayIntegrationWorkspaceRateLimits([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007397`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayIntegrationWorkspaceUsageLimits {
    Variant1(Vec<GatewayUsageLimit>),
    Variant2(TypedMap<JsonValue>),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayIntegrationWorkspaceUsageLimits {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayIntegrationWorkspaceUsageLimits([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006409`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayIntegrationWorkspacesBulkUpdateRequest {
    #[serde(rename = "workspaces", default)]
    pub workspaces: Optional<Vec<GatewayWorkspaceBinding>>,
    #[serde(rename = "global_workspace_access", default)]
    pub global_workspace_access: Optional<GatewayGlobalWorkspaceAccessInput>,
    #[serde(rename = "override_existing_workspace_access", default)]
    pub override_existing_workspace_access: Optional<bool>,
    #[serde(rename = "create_default_provider", default)]
    pub create_default_provider: Optional<bool>,
    #[serde(rename = "default_provider_slug", default)]
    pub default_provider_slug: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayIntegrationWorkspacesBulkUpdateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "workspaces",
            "global_workspace_access",
            "override_existing_workspace_access",
            "create_default_provider",
            "default_provider_slug",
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
        if !self.workspaces.is_unset() {
            map.serialize_entry("workspaces", &self.workspaces)?;
        }
        if !self.global_workspace_access.is_unset() {
            map.serialize_entry("global_workspace_access", &self.global_workspace_access)?;
        }
        if !self.override_existing_workspace_access.is_unset() {
            map.serialize_entry(
                "override_existing_workspace_access",
                &self.override_existing_workspace_access,
            )?;
        }
        if !self.create_default_provider.is_unset() {
            map.serialize_entry("create_default_provider", &self.create_default_provider)?;
        }
        if !self.default_provider_slug.is_unset() {
            map.serialize_entry("default_provider_slug", &self.default_provider_slug)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayIntegrationWorkspacesBulkUpdateRequest {
    pub fn builder() -> GatewayIntegrationWorkspacesBulkUpdateRequestBuilder {
        GatewayIntegrationWorkspacesBulkUpdateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006409";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayIntegrationWorkspacesBulkUpdateRequestBuilder {
    workspaces: Optional<Vec<GatewayWorkspaceBinding>>,
    global_workspace_access: Optional<GatewayGlobalWorkspaceAccessInput>,
    override_existing_workspace_access: Optional<bool>,
    create_default_provider: Optional<bool>,
    default_provider_slug: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayIntegrationWorkspacesBulkUpdateRequestBuilder {
    pub fn workspaces(mut self, value: Optional<Vec<GatewayWorkspaceBinding>>) -> Self {
        self.workspaces = value;
        self
    }
    pub fn global_workspace_access(
        mut self,
        value: Optional<GatewayGlobalWorkspaceAccessInput>,
    ) -> Self {
        self.global_workspace_access = value;
        self
    }
    pub fn override_existing_workspace_access(mut self, value: Optional<bool>) -> Self {
        self.override_existing_workspace_access = value;
        self
    }
    pub fn create_default_provider(mut self, value: Optional<bool>) -> Self {
        self.create_default_provider = value;
        self
    }
    pub fn default_provider_slug(mut self, value: Optional<String>) -> Self {
        self.default_provider_slug = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayIntegrationWorkspacesBulkUpdateRequest> {
        Ok(GatewayIntegrationWorkspacesBulkUpdateRequest {
            workspaces: self.workspaces,
            global_workspace_access: self.global_workspace_access,
            override_existing_workspace_access: self.override_existing_workspace_access,
            create_default_provider: self.create_default_provider,
            default_provider_slug: self.default_provider_slug,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayIntegrationWorkspacesBulkUpdateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayIntegrationWorkspacesBulkUpdateRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayIntegrationWorkspacesBulkUpdateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayIntegrationWorkspacesBulkUpdateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayIntegrationWorkspacesBulkUpdateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayIntegrationWorkspacesBulkUpdateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007415`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayIntegrationWorkspacesResponse {
    #[serde(rename = "total", default)]
    pub total: Optional<FiniteNumber>,
    #[serde(rename = "workspaces")]
    pub workspaces: Vec<GatewayIntegrationWorkspace>,
    #[serde(rename = "global_workspace_access")]
    pub global_workspace_access: GatewayGlobalWorkspaceAccess,
    #[serde(rename = "object")]
    pub object: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayIntegrationWorkspacesResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["total", "workspaces", "global_workspace_access", "object"];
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
        if !self.total.is_unset() {
            map.serialize_entry("total", &self.total)?;
        }
        map.serialize_entry("workspaces", &self.workspaces)?;
        map.serialize_entry("global_workspace_access", &self.global_workspace_access)?;
        map.serialize_entry("object", &self.object)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayIntegrationWorkspacesResponse {
    pub fn builder() -> GatewayIntegrationWorkspacesResponseBuilder {
        GatewayIntegrationWorkspacesResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007415";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayIntegrationWorkspacesResponseBuilder {
    total: Optional<FiniteNumber>,
    workspaces: Option<Vec<GatewayIntegrationWorkspace>>,
    global_workspace_access: Option<GatewayGlobalWorkspaceAccess>,
    object: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayIntegrationWorkspacesResponseBuilder {
    pub fn total(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total = value;
        self
    }
    pub fn workspaces(mut self, value: Vec<GatewayIntegrationWorkspace>) -> Self {
        self.workspaces = Some(value);
        self
    }
    pub fn global_workspace_access(mut self, value: GatewayGlobalWorkspaceAccess) -> Self {
        self.global_workspace_access = Some(value);
        self
    }
    pub fn object(mut self, value: String) -> Self {
        self.object = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayIntegrationWorkspacesResponse> {
        Ok(GatewayIntegrationWorkspacesResponse {
            total: self.total,
            workspaces: self
                .workspaces
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            global_workspace_access: self
                .global_workspace_access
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
    ) -> crate::Result<GatewayIntegrationWorkspacesResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayIntegrationWorkspacesResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayIntegrationWorkspacesResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayIntegrationWorkspacesResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayIntegrationWorkspacesResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayIntegrationWorkspacesResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000277`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayJSONKeysParameters {
    #[serde(rename = "keys")]
    pub keys: Vec<String>,
    #[serde(rename = "operator")]
    pub operator: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayJSONKeysParameters {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["keys", "operator"];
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
        map.serialize_entry("keys", &self.keys)?;
        map.serialize_entry("operator", &self.operator)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayJSONKeysParameters {
    pub fn builder() -> GatewayJSONKeysParametersBuilder {
        GatewayJSONKeysParametersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000277";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayJSONKeysParametersBuilder {
    keys: Option<Vec<String>>,
    operator: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayJSONKeysParametersBuilder {
    pub fn keys(mut self, value: Vec<String>) -> Self {
        self.keys = Some(value);
        self
    }
    pub fn operator(mut self, value: String) -> Self {
        self.operator = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayJSONKeysParameters> {
        Ok(GatewayJSONKeysParameters {
            keys: self
                .keys
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            operator: self
                .operator
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayJSONKeysParameters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayJSONKeysParameters::parse(value, mode)
    }
}
impl fmt::Debug for GatewayJSONKeysParametersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayJSONKeysParametersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayJSONKeysParameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayJSONKeysParameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000271`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayJSONSchemaParameters {
    #[serde(rename = "schema")]
    pub schema: GatewayJSONSchemaParametersSchema,
    #[serde(rename = "not", default)]
    pub not: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayJSONSchemaParameters {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["schema", "not"];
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
        map.serialize_entry("schema", &self.schema)?;
        if !self.not.is_unset() {
            map.serialize_entry("not", &self.not)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayJSONSchemaParameters {
    pub fn builder() -> GatewayJSONSchemaParametersBuilder {
        GatewayJSONSchemaParametersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000271";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayJSONSchemaParametersBuilder {
    schema: Option<GatewayJSONSchemaParametersSchema>,
    not: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayJSONSchemaParametersBuilder {
    pub fn schema(mut self, value: GatewayJSONSchemaParametersSchema) -> Self {
        self.schema = Some(value);
        self
    }
    pub fn not(mut self, value: Optional<bool>) -> Self {
        self.not = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayJSONSchemaParameters> {
        Ok(GatewayJSONSchemaParameters {
            schema: self
                .schema
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            not: self.not,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayJSONSchemaParameters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayJSONSchemaParameters::parse(value, mode)
    }
}
impl fmt::Debug for GatewayJSONSchemaParametersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayJSONSchemaParametersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayJSONSchemaParameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayJSONSchemaParameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000273`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayJSONSchemaParametersSchema {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayJSONSchemaParametersSchema {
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
impl GatewayJSONSchemaParametersSchema {
    pub fn builder() -> GatewayJSONSchemaParametersSchemaBuilder {
        GatewayJSONSchemaParametersSchemaBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000273";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayJSONSchemaParametersSchemaBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayJSONSchemaParametersSchemaBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayJSONSchemaParametersSchema> {
        Ok(GatewayJSONSchemaParametersSchema {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayJSONSchemaParametersSchema> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayJSONSchemaParametersSchema::parse(value, mode)
    }
}
impl fmt::Debug for GatewayJSONSchemaParametersSchemaBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayJSONSchemaParametersSchemaBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayJSONSchemaParametersSchema {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayJSONSchemaParametersSchema([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000225`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayJWTParameters {
    #[serde(rename = "jwksUri")]
    pub jwks_uri: String,
    #[serde(rename = "headerKey")]
    pub header_key: String,
    #[serde(rename = "cacheMaxAge", default)]
    pub cache_max_age: Optional<FiniteNumber>,
    #[serde(rename = "clockTolerance", default)]
    pub clock_tolerance: Optional<FiniteNumber>,
    #[serde(rename = "maxTokenAge", default)]
    pub max_token_age: Optional<String>,
    #[serde(rename = "algorithms", default)]
    pub algorithms: Optional<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayJWTParameters {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "jwksUri",
            "headerKey",
            "cacheMaxAge",
            "clockTolerance",
            "maxTokenAge",
            "algorithms",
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
        map.serialize_entry("jwksUri", &self.jwks_uri)?;
        map.serialize_entry("headerKey", &self.header_key)?;
        if !self.cache_max_age.is_unset() {
            map.serialize_entry("cacheMaxAge", &self.cache_max_age)?;
        }
        if !self.clock_tolerance.is_unset() {
            map.serialize_entry("clockTolerance", &self.clock_tolerance)?;
        }
        if !self.max_token_age.is_unset() {
            map.serialize_entry("maxTokenAge", &self.max_token_age)?;
        }
        if !self.algorithms.is_unset() {
            map.serialize_entry("algorithms", &self.algorithms)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayJWTParameters {
    pub fn builder() -> GatewayJWTParametersBuilder {
        GatewayJWTParametersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000225";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayJWTParametersBuilder {
    jwks_uri: Option<String>,
    header_key: Option<String>,
    cache_max_age: Optional<FiniteNumber>,
    clock_tolerance: Optional<FiniteNumber>,
    max_token_age: Optional<String>,
    algorithms: Optional<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayJWTParametersBuilder {
    pub fn jwks_uri(mut self, value: String) -> Self {
        self.jwks_uri = Some(value);
        self
    }
    pub fn header_key(mut self, value: String) -> Self {
        self.header_key = Some(value);
        self
    }
    pub fn cache_max_age(mut self, value: Optional<FiniteNumber>) -> Self {
        self.cache_max_age = value;
        self
    }
    pub fn clock_tolerance(mut self, value: Optional<FiniteNumber>) -> Self {
        self.clock_tolerance = value;
        self
    }
    pub fn max_token_age(mut self, value: Optional<String>) -> Self {
        self.max_token_age = value;
        self
    }
    pub fn algorithms(mut self, value: Optional<Vec<String>>) -> Self {
        self.algorithms = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayJWTParameters> {
        Ok(GatewayJWTParameters {
            jwks_uri: self
                .jwks_uri
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            header_key: self
                .header_key
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            cache_max_age: self.cache_max_age,
            clock_tolerance: self.clock_tolerance,
            max_token_age: self.max_token_age,
            algorithms: self.algorithms,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayJWTParameters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayJWTParameters::parse(value, mode)
    }
}
impl fmt::Debug for GatewayJWTParametersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayJWTParametersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayJWTParameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayJWTParameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000041`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayJsonObject(JsonObject);
impl GatewayJsonObject {
    pub fn new(value: JsonObject) -> Self {
        Self(value)
    }
    pub fn as_inner(&self) -> &JsonObject {
        &self.0
    }
    pub fn into_inner(self) -> JsonObject {
        self.0
    }
}
impl fmt::Debug for GatewayJsonObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayJsonObject([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000491`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayJsonValue(JsonValue);
impl GatewayJsonValue {
    pub fn new(value: JsonValue) -> Self {
        Self(value)
    }
    pub fn as_inner(&self) -> &JsonValue {
        &self.0
    }
    pub fn into_inner(self) -> JsonValue {
        self.0
    }
}
impl fmt::Debug for GatewayJsonValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayJsonValue([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayKnownApiKeyScope {
    AgentsInvoke,
    CompletionsWrite,
    LogsWrite,
    McpInvoke,
    PromptsRender,
    Unknown(String),
}
impl GatewayKnownApiKeyScope {
    pub fn as_str(&self) -> &str {
        match self {
            Self::AgentsInvoke => "agents.invoke",
            Self::CompletionsWrite => "completions.write",
            Self::LogsWrite => "logs.write",
            Self::McpInvoke => "mcp.invoke",
            Self::PromptsRender => "prompts.render",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayKnownApiKeyScope {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayKnownApiKeyScope {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "agents.invoke" => Self::AgentsInvoke,
            "completions.write" => Self::CompletionsWrite,
            "logs.write" => Self::LogsWrite,
            "mcp.invoke" => Self::McpInvoke,
            "prompts.render" => Self::PromptsRender,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayKnownApiKeyScope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayKnownApiKeyScope([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayKnownCacheMode {
    Semantic,
    Simple,
    Unknown(String),
}
impl GatewayKnownCacheMode {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Semantic => "semantic",
            Self::Simple => "simple",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayKnownCacheMode {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayKnownCacheMode {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "semantic" => Self::Semantic,
            "simple" => Self::Simple,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayKnownCacheMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayKnownCacheMode([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayKnownConfigStrategy {
    Fallback,
    Loadbalance,
    Single,
    Unknown(String),
}
impl GatewayKnownConfigStrategy {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Fallback => "fallback",
            Self::Loadbalance => "loadbalance",
            Self::Single => "single",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayKnownConfigStrategy {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayKnownConfigStrategy {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "fallback" => Self::Fallback,
            "loadbalance" => Self::Loadbalance,
            "single" => Self::Single,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayKnownConfigStrategy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayKnownConfigStrategy([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayKnownMcpAuthType {
    Headers,
    None,
    OauthAuto,
    OauthClientCredentials,
    Unknown(String),
}
impl GatewayKnownMcpAuthType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Headers => "headers",
            Self::None => "none",
            Self::OauthAuto => "oauth_auto",
            Self::OauthClientCredentials => "oauth_client_credentials",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayKnownMcpAuthType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayKnownMcpAuthType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "headers" => Self::Headers,
            "none" => Self::None,
            "oauth_auto" => Self::OauthAuto,
            "oauth_client_credentials" => Self::OauthClientCredentials,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayKnownMcpAuthType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayKnownMcpAuthType([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayKnownMcpTransport {
    Http,
    Interactive,
    Sse,
    Unknown(String),
}
impl GatewayKnownMcpTransport {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Http => "http",
            Self::Interactive => "interactive",
            Self::Sse => "sse",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayKnownMcpTransport {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayKnownMcpTransport {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "http" => Self::Http,
            "interactive" => Self::Interactive,
            "sse" => Self::Sse,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayKnownMcpTransport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayKnownMcpTransport([REDACTED])")
    }
}
