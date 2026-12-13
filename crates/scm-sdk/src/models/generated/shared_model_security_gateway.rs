//! Generated native models. Regenerate with tools/generate_models.py.
#![allow(clippy::large_enum_variant)]
#![allow(unused_imports)]
use super::support::*;
use super::*;
use crate::data::{FiniteNumber, JsonObject, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract for frozen schema `s009995`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ModelResponse {
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(rename = "tsg_id")]
    pub tsg_id: String,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "updated_at")]
    pub updated_at: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "latest_version_uuid", default)]
    pub latest_version_uuid: Patch<String>,
    #[serde(rename = "latest_version_fingerprint", default)]
    pub latest_version_fingerprint: Patch<String>,
    #[serde(rename = "latest_version_revision", default)]
    pub latest_version_revision: Patch<String>,
    #[serde(rename = "latest_version_hf_commit_sha", default)]
    pub latest_version_hf_commit_sha: Patch<String>,
    #[serde(rename = "latest_version_outcome", default)]
    pub latest_version_outcome: Patch<String>,
    #[serde(rename = "latest_version_formats", default)]
    pub latest_version_formats: Patch<Vec<String>>,
    #[serde(rename = "latest_version_source_types", default)]
    pub latest_version_source_types: Patch<Vec<String>>,
    #[serde(rename = "latest_version_scan_time", default)]
    pub latest_version_scan_time: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ModelResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "uuid",
            "tsg_id",
            "created_at",
            "updated_at",
            "name",
            "latest_version_uuid",
            "latest_version_fingerprint",
            "latest_version_revision",
            "latest_version_hf_commit_sha",
            "latest_version_outcome",
            "latest_version_formats",
            "latest_version_source_types",
            "latest_version_scan_time",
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
        map.serialize_entry("uuid", &self.uuid)?;
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("updated_at", &self.updated_at)?;
        map.serialize_entry("name", &self.name)?;
        if !self.latest_version_uuid.is_unset() {
            map.serialize_entry("latest_version_uuid", &self.latest_version_uuid)?;
        }
        if !self.latest_version_fingerprint.is_unset() {
            map.serialize_entry(
                "latest_version_fingerprint",
                &self.latest_version_fingerprint,
            )?;
        }
        if !self.latest_version_revision.is_unset() {
            map.serialize_entry("latest_version_revision", &self.latest_version_revision)?;
        }
        if !self.latest_version_hf_commit_sha.is_unset() {
            map.serialize_entry(
                "latest_version_hf_commit_sha",
                &self.latest_version_hf_commit_sha,
            )?;
        }
        if !self.latest_version_outcome.is_unset() {
            map.serialize_entry("latest_version_outcome", &self.latest_version_outcome)?;
        }
        if !self.latest_version_formats.is_unset() {
            map.serialize_entry("latest_version_formats", &self.latest_version_formats)?;
        }
        if !self.latest_version_source_types.is_unset() {
            map.serialize_entry(
                "latest_version_source_types",
                &self.latest_version_source_types,
            )?;
        }
        if !self.latest_version_scan_time.is_unset() {
            map.serialize_entry("latest_version_scan_time", &self.latest_version_scan_time)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ModelResponse {
    pub fn builder() -> ModelResponseBuilder {
        ModelResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009995";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ModelResponseBuilder {
    uuid: Option<String>,
    tsg_id: Option<String>,
    created_at: Option<String>,
    updated_at: Option<String>,
    name: Option<String>,
    latest_version_uuid: Patch<String>,
    latest_version_fingerprint: Patch<String>,
    latest_version_revision: Patch<String>,
    latest_version_hf_commit_sha: Patch<String>,
    latest_version_outcome: Patch<String>,
    latest_version_formats: Patch<Vec<String>>,
    latest_version_source_types: Patch<Vec<String>>,
    latest_version_scan_time: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl ModelResponseBuilder {
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
        self
    }
    pub fn tsg_id(mut self, value: String) -> Self {
        self.tsg_id = Some(value);
        self
    }
    pub fn created_at(mut self, value: String) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn updated_at(mut self, value: String) -> Self {
        self.updated_at = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn latest_version_uuid(mut self, value: Patch<String>) -> Self {
        self.latest_version_uuid = value;
        self
    }
    pub fn latest_version_fingerprint(mut self, value: Patch<String>) -> Self {
        self.latest_version_fingerprint = value;
        self
    }
    pub fn latest_version_revision(mut self, value: Patch<String>) -> Self {
        self.latest_version_revision = value;
        self
    }
    pub fn latest_version_hf_commit_sha(mut self, value: Patch<String>) -> Self {
        self.latest_version_hf_commit_sha = value;
        self
    }
    pub fn latest_version_outcome(mut self, value: Patch<String>) -> Self {
        self.latest_version_outcome = value;
        self
    }
    pub fn latest_version_formats(mut self, value: Patch<Vec<String>>) -> Self {
        self.latest_version_formats = value;
        self
    }
    pub fn latest_version_source_types(mut self, value: Patch<Vec<String>>) -> Self {
        self.latest_version_source_types = value;
        self
    }
    pub fn latest_version_scan_time(mut self, value: Patch<String>) -> Self {
        self.latest_version_scan_time = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ModelResponse> {
        Ok(ModelResponse {
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tsg_id: self
                .tsg_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            latest_version_uuid: self.latest_version_uuid,
            latest_version_fingerprint: self.latest_version_fingerprint,
            latest_version_revision: self.latest_version_revision,
            latest_version_hf_commit_sha: self.latest_version_hf_commit_sha,
            latest_version_outcome: self.latest_version_outcome,
            latest_version_formats: self.latest_version_formats,
            latest_version_source_types: self.latest_version_source_types,
            latest_version_scan_time: self.latest_version_scan_time,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ModelResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ModelResponse::parse(value, mode)
    }
}
impl fmt::Debug for ModelResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ModelResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelResponse([REDACTED])")
    }
}

/// Capability-preserving alias of the canonical native model.
pub type Model = ModelResponse;
