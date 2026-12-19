//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.operations.candidate_push`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.operations.candidate_push.CandidatePushRequestModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CandidatePushRequestModel {
    #[serde(rename = "admin")]
    pub admin: Vec<String>,
    #[serde(rename = "description")]
    pub description: String,
    #[serde(rename = "folders")]
    pub folders: Vec<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CandidatePushRequestModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["admin", "description", "folders"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("admin", &self.admin)?;
        map.serialize_entry("description", &self.description)?;
        map.serialize_entry("folders", &self.folders)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CandidatePushRequestModel {
    pub fn builder() -> CandidatePushRequestModelBuilder {
        <CandidatePushRequestModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct CandidatePushRequestModelBuilder {
    admin: Option<Vec<String>>,
    description: Option<String>,
    folders: Option<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl CandidatePushRequestModelBuilder {
    pub fn admin(mut self, value: Vec<String>) -> Self {
        self.admin = Some(value);
        self
    }
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    pub fn folders(mut self, value: Vec<String>) -> Self {
        self.folders = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CandidatePushRequestModel> {
        Ok(CandidatePushRequestModel {
            admin: self
                .admin
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            folders: self
                .folders
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for CandidatePushRequestModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CandidatePushRequestModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for CandidatePushRequestModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CandidatePushRequestModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.operations.candidate_push.CandidatePushResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CandidatePushResponseModel {
    #[serde(rename = "job_id")]
    pub job_id: String,
    #[serde(rename = "message")]
    pub message: String,
    #[serde(rename = "success")]
    pub success: bool,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CandidatePushResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["job_id", "message", "success"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("job_id", &self.job_id)?;
        map.serialize_entry("message", &self.message)?;
        map.serialize_entry("success", &self.success)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CandidatePushResponseModel {
    pub fn builder() -> CandidatePushResponseModelBuilder {
        <CandidatePushResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct CandidatePushResponseModelBuilder {
    job_id: Option<String>,
    message: Option<String>,
    success: Option<bool>,
    extensions: Extensions<JsonValue>,
}
impl CandidatePushResponseModelBuilder {
    pub fn job_id(mut self, value: String) -> Self {
        self.job_id = Some(value);
        self
    }
    pub fn message(mut self, value: String) -> Self {
        self.message = Some(value);
        self
    }
    pub fn success(mut self, value: bool) -> Self {
        self.success = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CandidatePushResponseModel> {
        Ok(CandidatePushResponseModel {
            job_id: self
                .job_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            message: self
                .message
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            success: self
                .success
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for CandidatePushResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CandidatePushResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for CandidatePushResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CandidatePushResponseModel([REDACTED])")
    }
}
