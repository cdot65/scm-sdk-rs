//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.objects.http_server_profiles`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.http_server_profiles.HTTPServerProfileBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct HTTPServerProfileBaseModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "format", default)]
    pub format: Patch<TypedMap<PayloadFormatModel>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "server")]
    pub server: Vec<ServerModel>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "tag_registration", default)]
    pub tag_registration: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for HTTPServerProfileBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device",
            "folder",
            "format",
            "name",
            "server",
            "snippet",
            "tag_registration",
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
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.format.is_unset() {
            map.serialize_entry("format", &self.format)?;
        }
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("server", &self.server)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.tag_registration.is_unset() {
            map.serialize_entry("tag_registration", &self.tag_registration)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl HTTPServerProfileBaseModel {
    pub fn builder() -> HTTPServerProfileBaseModelBuilder {
        <HTTPServerProfileBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct HTTPServerProfileBaseModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    format: Patch<TypedMap<PayloadFormatModel>>,
    name: Option<String>,
    server: Option<Vec<ServerModel>>,
    snippet: Patch<String>,
    tag_registration: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl HTTPServerProfileBaseModelBuilder {
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn format(mut self, value: Patch<TypedMap<PayloadFormatModel>>) -> Self {
        self.format = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn server(mut self, value: Vec<ServerModel>) -> Self {
        self.server = Some(value);
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn tag_registration(mut self, value: Patch<bool>) -> Self {
        self.tag_registration = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<HTTPServerProfileBaseModel> {
        Ok(HTTPServerProfileBaseModel {
            description: self.description,
            device: self.device,
            folder: self.folder,
            format: self.format,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            server: self
                .server
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            tag_registration: self.tag_registration,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for HTTPServerProfileBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HTTPServerProfileBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for HTTPServerProfileBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HTTPServerProfileBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.http_server_profiles.HTTPServerProfileCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct HTTPServerProfileCreateModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "format", default)]
    pub format: Patch<TypedMap<PayloadFormatModel>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "server")]
    pub server: Vec<ServerModel>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "tag_registration", default)]
    pub tag_registration: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for HTTPServerProfileCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device",
            "folder",
            "format",
            "name",
            "server",
            "snippet",
            "tag_registration",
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
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.format.is_unset() {
            map.serialize_entry("format", &self.format)?;
        }
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("server", &self.server)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.tag_registration.is_unset() {
            map.serialize_entry("tag_registration", &self.tag_registration)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl HTTPServerProfileCreateModel {
    pub fn builder() -> HTTPServerProfileCreateModelBuilder {
        <HTTPServerProfileCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct HTTPServerProfileCreateModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    format: Patch<TypedMap<PayloadFormatModel>>,
    name: Option<String>,
    server: Option<Vec<ServerModel>>,
    snippet: Patch<String>,
    tag_registration: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl HTTPServerProfileCreateModelBuilder {
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn format(mut self, value: Patch<TypedMap<PayloadFormatModel>>) -> Self {
        self.format = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn server(mut self, value: Vec<ServerModel>) -> Self {
        self.server = Some(value);
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn tag_registration(mut self, value: Patch<bool>) -> Self {
        self.tag_registration = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<HTTPServerProfileCreateModel> {
        Ok(HTTPServerProfileCreateModel {
            description: self.description,
            device: self.device,
            folder: self.folder,
            format: self.format,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            server: self
                .server
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            tag_registration: self.tag_registration,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for HTTPServerProfileCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HTTPServerProfileCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for HTTPServerProfileCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HTTPServerProfileCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.http_server_profiles.HTTPServerProfileResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct HTTPServerProfileResponseModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "format", default)]
    pub format: Patch<TypedMap<PayloadFormatModel>>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "server")]
    pub server: Vec<ServerModel>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "tag_registration", default)]
    pub tag_registration: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for HTTPServerProfileResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device",
            "folder",
            "format",
            "id",
            "name",
            "server",
            "snippet",
            "tag_registration",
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
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.format.is_unset() {
            map.serialize_entry("format", &self.format)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("server", &self.server)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.tag_registration.is_unset() {
            map.serialize_entry("tag_registration", &self.tag_registration)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl HTTPServerProfileResponseModel {
    pub fn builder() -> HTTPServerProfileResponseModelBuilder {
        <HTTPServerProfileResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct HTTPServerProfileResponseModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    format: Patch<TypedMap<PayloadFormatModel>>,
    id: Option<String>,
    name: Option<String>,
    server: Option<Vec<ServerModel>>,
    snippet: Patch<String>,
    tag_registration: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl HTTPServerProfileResponseModelBuilder {
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn format(mut self, value: Patch<TypedMap<PayloadFormatModel>>) -> Self {
        self.format = value;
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
    pub fn server(mut self, value: Vec<ServerModel>) -> Self {
        self.server = Some(value);
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn tag_registration(mut self, value: Patch<bool>) -> Self {
        self.tag_registration = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<HTTPServerProfileResponseModel> {
        Ok(HTTPServerProfileResponseModel {
            description: self.description,
            device: self.device,
            folder: self.folder,
            format: self.format,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            server: self
                .server
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            tag_registration: self.tag_registration,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for HTTPServerProfileResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HTTPServerProfileResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for HTTPServerProfileResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HTTPServerProfileResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.http_server_profiles.HTTPServerProfileUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct HTTPServerProfileUpdateModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "format", default)]
    pub format: Patch<TypedMap<PayloadFormatModel>>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "server")]
    pub server: Vec<ServerModel>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "tag_registration", default)]
    pub tag_registration: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for HTTPServerProfileUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device",
            "folder",
            "format",
            "id",
            "name",
            "server",
            "snippet",
            "tag_registration",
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
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.format.is_unset() {
            map.serialize_entry("format", &self.format)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("server", &self.server)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.tag_registration.is_unset() {
            map.serialize_entry("tag_registration", &self.tag_registration)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl HTTPServerProfileUpdateModel {
    pub fn builder() -> HTTPServerProfileUpdateModelBuilder {
        <HTTPServerProfileUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct HTTPServerProfileUpdateModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    format: Patch<TypedMap<PayloadFormatModel>>,
    id: Option<String>,
    name: Option<String>,
    server: Option<Vec<ServerModel>>,
    snippet: Patch<String>,
    tag_registration: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl HTTPServerProfileUpdateModelBuilder {
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn format(mut self, value: Patch<TypedMap<PayloadFormatModel>>) -> Self {
        self.format = value;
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
    pub fn server(mut self, value: Vec<ServerModel>) -> Self {
        self.server = Some(value);
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn tag_registration(mut self, value: Patch<bool>) -> Self {
        self.tag_registration = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<HTTPServerProfileUpdateModel> {
        Ok(HTTPServerProfileUpdateModel {
            description: self.description,
            device: self.device,
            folder: self.folder,
            format: self.format,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            server: self
                .server
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            tag_registration: self.tag_registration,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for HTTPServerProfileUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HTTPServerProfileUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for HTTPServerProfileUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HTTPServerProfileUpdateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.http_server_profiles.PayloadFormatModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PayloadFormatModel {
    #[serde(rename = "headers", default)]
    pub headers: Patch<Vec<TypedMap<String>>>,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "params", default)]
    pub params: Patch<Vec<TypedMap<String>>>,
    #[serde(rename = "payload", default)]
    pub payload: Patch<String>,
    #[serde(rename = "url_format", default)]
    pub url_format: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PayloadFormatModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["headers", "name", "params", "payload", "url_format"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.headers.is_unset() {
            map.serialize_entry("headers", &self.headers)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.params.is_unset() {
            map.serialize_entry("params", &self.params)?;
        }
        if !self.payload.is_unset() {
            map.serialize_entry("payload", &self.payload)?;
        }
        if !self.url_format.is_unset() {
            map.serialize_entry("url_format", &self.url_format)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PayloadFormatModel {
    pub fn builder() -> PayloadFormatModelBuilder {
        <PayloadFormatModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct PayloadFormatModelBuilder {
    headers: Patch<Vec<TypedMap<String>>>,
    name: Patch<String>,
    params: Patch<Vec<TypedMap<String>>>,
    payload: Patch<String>,
    url_format: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl PayloadFormatModelBuilder {
    pub fn headers(mut self, value: Patch<Vec<TypedMap<String>>>) -> Self {
        self.headers = value;
        self
    }
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn params(mut self, value: Patch<Vec<TypedMap<String>>>) -> Self {
        self.params = value;
        self
    }
    pub fn payload(mut self, value: Patch<String>) -> Self {
        self.payload = value;
        self
    }
    pub fn url_format(mut self, value: Patch<String>) -> Self {
        self.url_format = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PayloadFormatModel> {
        Ok(PayloadFormatModel {
            headers: self.headers,
            name: self.name,
            params: self.params,
            payload: self.payload,
            url_format: self.url_format,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for PayloadFormatModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PayloadFormatModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for PayloadFormatModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PayloadFormatModel([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.objects.http_server_profiles.ServerModel.http_method`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ServerModelHttpMethod {
    Get,
    Post,
    Put,
    Delete,
    Unknown(String),
}
impl ServerModelHttpMethod {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Get => "GET",
            Self::Post => "POST",
            Self::Put => "PUT",
            Self::Delete => "DELETE",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for ServerModelHttpMethod {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ServerModelHttpMethod {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "GET" => Self::Get,
            "POST" => Self::Post,
            "PUT" => Self::Put,
            "DELETE" => Self::Delete,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ServerModelHttpMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ServerModelHttpMethod([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.objects.http_server_profiles.ServerModel.protocol`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ServerModelProtocol {
    Http,
    Https,
    Unknown(String),
}
impl ServerModelProtocol {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Http => "HTTP",
            Self::Https => "HTTPS",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for ServerModelProtocol {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ServerModelProtocol {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "HTTP" => Self::Http,
            "HTTPS" => Self::Https,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ServerModelProtocol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ServerModelProtocol([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.objects.http_server_profiles.ServerModel.tls_version`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ServerModelTlsVersion {
    V1Dot0,
    V1Dot1,
    V1Dot2,
    V1Dot3,
    Unknown(String),
}
impl ServerModelTlsVersion {
    pub fn as_str(&self) -> &str {
        match self {
            Self::V1Dot0 => "1.0",
            Self::V1Dot1 => "1.1",
            Self::V1Dot2 => "1.2",
            Self::V1Dot3 => "1.3",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for ServerModelTlsVersion {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ServerModelTlsVersion {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "1.0" => Self::V1Dot0,
            "1.1" => Self::V1Dot1,
            "1.2" => Self::V1Dot2,
            "1.3" => Self::V1Dot3,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ServerModelTlsVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ServerModelTlsVersion([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.http_server_profiles.ServerModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ServerModel {
    #[serde(rename = "address")]
    pub address: String,
    #[serde(rename = "certificate_profile", default)]
    pub certificate_profile: Patch<String>,
    #[serde(rename = "http_method", default)]
    pub http_method: Patch<ServerModelHttpMethod>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "password", default)]
    pub password: Patch<String>,
    #[serde(rename = "port")]
    pub port: i64,
    #[serde(rename = "protocol")]
    pub protocol: ServerModelProtocol,
    #[serde(rename = "tls_version", default)]
    pub tls_version: Patch<ServerModelTlsVersion>,
    #[serde(rename = "username", default)]
    pub username: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ServerModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "address",
            "certificate_profile",
            "http_method",
            "name",
            "password",
            "port",
            "protocol",
            "tls_version",
            "username",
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
        map.serialize_entry("address", &self.address)?;
        if !self.certificate_profile.is_unset() {
            map.serialize_entry("certificate_profile", &self.certificate_profile)?;
        }
        if !self.http_method.is_unset() {
            map.serialize_entry("http_method", &self.http_method)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.password.is_unset() {
            map.serialize_entry("password", &self.password)?;
        }
        map.serialize_entry("port", &self.port)?;
        map.serialize_entry("protocol", &self.protocol)?;
        if !self.tls_version.is_unset() {
            map.serialize_entry("tls_version", &self.tls_version)?;
        }
        if !self.username.is_unset() {
            map.serialize_entry("username", &self.username)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ServerModel {
    pub fn builder() -> ServerModelBuilder {
        <ServerModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ServerModelBuilder {
    address: Option<String>,
    certificate_profile: Patch<String>,
    http_method: Patch<ServerModelHttpMethod>,
    name: Option<String>,
    password: Patch<String>,
    port: Option<i64>,
    protocol: Option<ServerModelProtocol>,
    tls_version: Patch<ServerModelTlsVersion>,
    username: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl ServerModelBuilder {
    pub fn address(mut self, value: String) -> Self {
        self.address = Some(value);
        self
    }
    pub fn certificate_profile(mut self, value: Patch<String>) -> Self {
        self.certificate_profile = value;
        self
    }
    pub fn http_method(mut self, value: Patch<ServerModelHttpMethod>) -> Self {
        self.http_method = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn password(mut self, value: Patch<String>) -> Self {
        self.password = value;
        self
    }
    pub fn port(mut self, value: i64) -> Self {
        self.port = Some(value);
        self
    }
    pub fn protocol(mut self, value: ServerModelProtocol) -> Self {
        self.protocol = Some(value);
        self
    }
    pub fn tls_version(mut self, value: Patch<ServerModelTlsVersion>) -> Self {
        self.tls_version = value;
        self
    }
    pub fn username(mut self, value: Patch<String>) -> Self {
        self.username = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ServerModel> {
        Ok(ServerModel {
            address: self
                .address
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            certificate_profile: self.certificate_profile,
            http_method: self.http_method,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            password: self.password,
            port: self
                .port
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            protocol: self
                .protocol
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tls_version: self.tls_version,
            username: self.username,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ServerModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ServerModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ServerModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ServerModel([REDACTED])")
    }
}
